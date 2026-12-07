use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

enum DatabaseHandle {
    SQLite { path: String },
    Http { kind: String, base_url: String, headers: HashMap<String, String> },
}

static DATABASE_HANDLES: OnceLock<Mutex<HashMap<i64, DatabaseHandle>>> = OnceLock::new();
static NEXT_DATABASE_HANDLE: OnceLock<Mutex<i64>> = OnceLock::new();

fn handles() -> &'static Mutex<HashMap<i64, DatabaseHandle>> {
    DATABASE_HANDLES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn next_handle() -> i64 {
    let lock = NEXT_DATABASE_HANDLE.get_or_init(|| Mutex::new(1000));
    let mut value = lock.lock().unwrap();
    *value = value.wrapping_add(1);
    *value
}

fn config_value(config: &str) -> Value {
    serde_json::from_str(config).unwrap_or_else(|_| {
        let mut map = Map::new();
        map.insert("database".to_string(), Value::String(config.to_string()));
        Value::Object(map)
    })
}

fn string_config(config: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| config.get(*key).and_then(Value::as_str).map(str::to_string))
}

fn json_error(error: impl std::fmt::Display) -> String {
    json!({"ok": false, "error": error.to_string()}).to_string()
}

pub fn supported_drivers() -> String {
    json!({
        "sqlite": "supported",
        "graphql": "supported-http",
        "firebase": "supported-rest",
        "mongodb": "supported-atlas-data-api",
        "mysql": "native-driver-required",
        "pgsql": "native-driver-required",
        "postgres": "native-driver-required",
        "mssql": "native-driver-required",
        "odbc": "native-driver-required",
        "oracle": "native-driver-required"
    }).to_string()
}

pub fn connect(kind: &str, config: &str) -> String {
    let kind = kind.trim().to_ascii_lowercase();
    let kind = match kind.as_str() {
        "postgres" | "postgresql" | "pg" => "pgsql",
        "sqlserver" | "ms-sql" => "mssql",
        "firestore" => "firebase",
        "atlas" => "mongodb",
        other => other,
    };
    let parsed = config_value(config);
    match kind {
        "sqlite" | "sqlite3" => {
            let path = string_config(&parsed, &["path", "database", "file"]).unwrap_or_else(|| ":memory:".to_string());
            let path = if path == ":memory:" {
                std::env::temp_dir()
                    .join(format!("lumex-db-{}-{}.sqlite", std::process::id(), next_handle()))
                    .to_string_lossy()
                    .to_string()
            } else {
                path
            };
            if let Some(parent) = std::path::Path::new(&path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let check = run_sqlite(&path, "SELECT 1;");
            if check.starts_with("error:") {
                return json_error(check.trim_start_matches("error:").trim());
            }
            let handle = next_handle();
            handles().lock().unwrap().insert(handle, DatabaseHandle::SQLite { path });
            json!({"ok": true, "handle": handle, "driver": "sqlite"}).to_string()
        }
        "graphql" | "firebase" | "mongodb" => {
            let base_url = string_config(&parsed, &["url", "endpoint", "baseUrl", "database"]).unwrap_or_default();
            if base_url.is_empty() {
                return json!({"ok": false, "error": "missing url/endpoint"}).to_string();
            }
            let mut headers = HashMap::new();
            if let Some(auth) = string_config(&parsed, &["apiKey", "token", "authorization"]) {
                headers.insert(if kind == "graphql" { "Authorization".to_string() } else { "api-key".to_string() }, auth);
            }
            let handle = next_handle();
            handles().lock().unwrap().insert(handle, DatabaseHandle::Http { kind: kind.to_string(), base_url, headers });
            json!({"ok": true, "handle": handle, "driver": kind}).to_string()
        }
        "mysql" | "pgsql" | "mssql" | "odbc" | "oracle" => {
            json!({
                "ok": false,
                "error": format!("{} requires a native driver and has not been enabled for this build", kind),
                "supportedKind": kind
            }).to_string()
        }
        _ => json!({"ok": false, "error": format!("unknown database driver: {kind}")}).to_string(),
    }
}

fn sqlite_program(sql: &str, params: &[Value]) -> String {
    let mut result = sql.to_string();
    for (index, value) in params.iter().enumerate() {
        let replacement = match value {
            Value::Null => "NULL".to_string(),
            Value::Bool(value) => if *value { "1".to_string() } else { "0".to_string() },
            Value::Number(value) => value.to_string(),
            Value::String(value) => format!("'{}'", value.replace('\'', "''")),
            other => format!("'{}'", other.to_string().replace('\'', "''")),
        };
        result = result.replacen(&format!("?{}", index + 1), &replacement, 1);
        result = result.replacen("?", &replacement, 1);
    }
    result
}

fn find_sqlite3() -> Option<String> {
    if let Ok(path) = std::env::var("LUMEX_SQLITE3") {
        if !path.is_empty() {
            return Some(path);
        }
    }
    ["sqlite3.exe", "sqlite3"].iter().find_map(|name| {
        std::process::Command::new(name).arg("--version").output().ok().map(|_| name.to_string())
    })
}

fn run_sqlite(path: &str, sql: &str) -> String {
    let executable = match find_sqlite3() {
        Some(path) => path,
        None => return "error: sqlite3 executable not found".to_string(),
    };
    let output = std::process::Command::new(executable)
        .arg("-json")
        .arg(path)
        .arg(sql)
        .output();
    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            if !output.status.success() || !stderr.is_empty() {
                format!("error: {}", if stderr.is_empty() { stdout } else { stderr })
            } else if stdout.is_empty() {
                "[]".to_string()
            } else {
                stdout
            }
        }
        Err(error) => format!("error: {error}"),
    }
}

fn http_request(handle: &DatabaseHandle, method: &str, payload: &str) -> String {
    let (kind, base_url, headers) = match handle {
        DatabaseHandle::Http { kind, base_url, headers } => (kind, base_url, headers),
        _ => return json_error("handle is not an HTTP database"),
    };
    let body = serde_json::from_str::<Value>(payload).unwrap_or_else(|_| json!({"query": payload}));
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let runtime = match runtime {
        Ok(runtime) => runtime,
        Err(error) => return json_error(error),
    };
    runtime.block_on(async {
        let client = reqwest::Client::new();
        let mut request = match method {
            "GET" => client.get(base_url),
            "DELETE" => client.delete(base_url),
            _ => client.post(base_url),
        };
        for (name, value) in headers {
            request = request.header(name, value);
        }
        match request.json(&body).send().await {
            Ok(response) => {
                let status = response.status();
                match response.text().await {
                    Ok(text) => match serde_json::from_str::<Value>(&text) {
                        Ok(value) => json!({"ok": status.is_success(), "status": status.as_u16(), "driver": kind, "data": value}).to_string(),
                        Err(_) => json!({"ok": status.is_success(), "status": status.as_u16(), "driver": kind, "text": text}).to_string(),
                    },
                    Err(error) => json_error(error),
                }
            }
            Err(error) => json_error(error),
        }
    })
}

pub fn query(handle: i64, sql: &str, params_json: &str) -> String {
    let params: Vec<Value> = serde_json::from_str(params_json).unwrap_or_else(|_| Vec::new());
    let handles = handles().lock().unwrap();
    match handles.get(&handle) {
        Some(DatabaseHandle::SQLite { path }) => {
            let program = sqlite_program(sql, &params);
            let output = run_sqlite(path, &program);
            if output.starts_with("error:") {
                json_error(output.trim_start_matches("error:").trim())
            } else {
                match serde_json::from_str::<Value>(&output) {
                    Ok(Value::Array(rows)) => json!({"ok": true, "rows": rows}).to_string(),
                    Ok(rows) => json!({"ok": true, "rows": rows}).to_string(),
                    Err(error) => json_error(format!("invalid sqlite json output: {error}; output={output}")),
                }
            }
        }
        Some(handle @ DatabaseHandle::Http { .. }) => http_request(handle, "POST", sql),
        None => json_error("unknown database handle"),
    }
}

pub fn execute(handle: i64, sql: &str, params_json: &str) -> String {
    let params: Vec<Value> = serde_json::from_str(params_json).unwrap_or_else(|_| Vec::new());
    let handles = handles().lock().unwrap();
    match handles.get(&handle) {
        Some(DatabaseHandle::SQLite { path }) => {
            let program = sqlite_program(sql, &params);
            let output = run_sqlite(path, &program);
            if output.starts_with("error:") {
                json_error(output.trim_start_matches("error:").trim())
            } else {
                json!({"ok": true, "changes": 0, "lastInsertRowId": null}).to_string()
            }
        }
        Some(handle @ DatabaseHandle::Http { .. }) => http_request(handle, "POST", sql),
        None => json_error("unknown database handle"),
    }
}

pub fn close(handle: i64) -> String {
    match handles().lock().unwrap().remove(&handle) {
        Some(_) => json!({"ok": true}).to_string(),
        None => json_error("unknown database handle"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_connect_execute_and_query() {
        if find_sqlite3().is_none() {
            return;
        }
        let connected = serde_json::from_str::<Value>(&connect("sqlite", r#"{"path":":memory:"}"#)).unwrap();
        let handle = connected["handle"].as_i64().unwrap();
        let created = execute(handle, "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT);", "[]");
        assert_eq!(serde_json::from_str::<Value>(&created).unwrap()["ok"], true);
        let inserted = execute(handle, "INSERT INTO users(name) VALUES (?);", r#"["Ada"]"#);
        assert_eq!(serde_json::from_str::<Value>(&inserted).unwrap()["ok"], true);
        let queried = serde_json::from_str::<Value>(&query(handle, "SELECT id, name FROM users;", "[]")).unwrap();
        assert_eq!(queried["ok"], true);
        assert_eq!(queried["rows"][0]["name"], "Ada");
        close(handle);
    }

    #[test]
    fn unsupported_native_drivers_return_typed_errors() {
        let result = serde_json::from_str::<Value>(&connect("mysql", "{}")).unwrap();
        assert_eq!(result["ok"], false);
        assert!(result["error"].as_str().unwrap().contains("native driver"));
    }
}

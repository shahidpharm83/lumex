use lumex_sdk::compiler::ProjectRuntime;
use lumex_ui_renderer::catalog_contracts::sdk_widget_contracts;
use lumex_ui_renderer::ui_runtime::{
    apply_state_bindings, compile_ui_with_contracts, TargetPlatform, UiDocument, UiEvent,
};
use lumex_ui_renderer::web_renderer::write_web_bundle;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    if let Err(error) = run() {
        eprintln!("lumex-ui: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut source_path = None;
    let mut explicit_source = false;
    let mut manifest_path = PathBuf::from("lumex.toml");
    let mut platform = TargetPlatform::Web;
    let mut width = 1280.0;
    let mut height = 800.0;
    let mut dark_mode = false;
    let mut output_path = None;
    let mut serve = false;
    let mut run_native = false;
    let mut build_windows = false;
    let mut port = 4173u16;
    let mut watch = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--source" => {
                source_path = args.next();
                explicit_source = true;
            }
            "--manifest" => {
                manifest_path = PathBuf::from(args.next().ok_or("--manifest needs a path")?)
            }
            "--platform" => {
                let value = args.next().ok_or("--platform needs a value")?;
                platform = TargetPlatform::parse(&value)?;
            }
            "--width" => {
                width = args
                    .next()
                    .ok_or("--width needs a value")?
                    .parse()
                    .map_err(|_| "--width must be a number")?;
            }
            "--height" => {
                height = args
                    .next()
                    .ok_or("--height needs a value")?
                    .parse()
                    .map_err(|_| "--height must be a number")?;
            }
            "--dark" => dark_mode = true,
            "--output" | "--out-dir" => output_path = args.next().map(PathBuf::from),
            "--serve" => serve = true,
            "--run" => run_native = true,
            "--build" => build_windows = true,
            "--watch" => watch = true,
            "--port" => {
                port = args
                    .next()
                    .ok_or("--port needs a value")?
                    .parse()
                    .map_err(|_| "--port must be a valid TCP port")?;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: lumex-ui [--manifest FILE | --source FILE] --platform web --serve [--port PORT] [--dark] [--watch]"
                );
                println!("       lumex-ui [--manifest FILE | --source FILE] --platform web --output DIR [--dark]");
                println!("       lumex-ui [--manifest FILE | --source FILE] --platform windows --run [--dark] [--watch]");
                println!("       lumex-ui [--manifest FILE | --source FILE] --platform windows --build --output FILE.exe [--dark]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument '{arg}'")),
        }
    }

    let manifest_content = if explicit_source {
        None
    } else {
        Some(fs::read_to_string(&manifest_path).map_err(|error| {
            format!(
                "cannot read project manifest '{}': {error}",
                manifest_path.display()
            )
        })?)
    };
    let source_path = if let Some(source_path) = source_path {
        PathBuf::from(source_path)
    } else {
        source_path_from_manifest(
            &manifest_path,
            manifest_content
                .as_deref()
                .expect("project manifest was loaded"),
        )?
    };
    let project_root = manifest_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let source = fs::read_to_string(&source_path)
        .map_err(|error| format!("cannot read '{}': {error}", source_path.display()))?;
    let source = expand_ui_components(&source, &source_path)?;
    let entry_path = manifest_content
        .as_deref()
        .map(|manifest| entry_path_from_manifest(&manifest_path, manifest))
        .transpose()?
        .flatten();

    let operation_count = [serve, run_native, build_windows]
        .iter()
        .filter(|enabled| **enabled)
        .count();
    if operation_count > 1 {
        return Err("--serve, --run, and --build cannot be combined".to_string());
    }
    if output_path.is_some() && (serve || run_native) {
        return Err("--output cannot be combined with --serve or --run".to_string());
    }
    if run_native && platform != TargetPlatform::Windows {
        return Err("--run is currently supported only with --platform windows".to_string());
    }
    if build_windows && platform != TargetPlatform::Windows {
        return Err("--build is currently supported only with --platform windows".to_string());
    }
    if watch && !serve && !run_native {
        return Err(
            "--watch requires --serve or --run; live UI modes watch source files automatically"
                .to_string(),
        );
    }
    let mut document = compile_project_ui(&source, platform, width, height, dark_mode)?;
    let runtime = if (serve || run_native) && !explicit_source {
        entry_path
            .as_deref()
            .map(|entry_path| load_project_runtime(&project_root, entry_path))
            .transpose()?
    } else {
        None
    };
    if let Some(runtime) = &runtime {
        apply_state_bindings(&mut document, &runtime.store_snapshot())?;
    }
    let runtime = Arc::new(Mutex::new(runtime));

    if run_native {
        #[cfg(windows)]
        {
            let document = Arc::new(RwLock::new(document));
            let revision = Arc::new(AtomicU64::new(0));
            start_live_source_watcher(
                project_root,
                source_path,
                platform,
                width,
                height,
                dark_mode,
                Arc::clone(&document),
                Arc::clone(&revision),
                Arc::clone(&runtime),
                entry_path.clone(),
            )?;
            let handler = create_windows_event_handler(create_ui_event_dispatcher(
                Arc::clone(&runtime),
                Arc::clone(&document),
            ));
            return lumex_ui_renderer::windows_renderer::run_shared_document_with_event_handler(
                document, revision, handler,
            );
        }
        #[cfg(not(windows))]
        {
            return Err("the native Windows renderer can only run on Windows".to_string());
        }
    }
    if build_windows {
        let output_path = output_path.ok_or("--build requires --output FILE.exe")?;
        return build_windows_executable(&source, &output_path, dark_mode);
    }

    if let Some(output_path) = output_path {
        if platform != TargetPlatform::Web {
            return Err("--output is supported only with --platform web".to_string());
        }
        write_web_bundle(&document, &output_path)?;
        println!(
            "Rendered {} for Web into {}",
            document.screen,
            output_path.display()
        );
    } else if serve {
        if platform != TargetPlatform::Web {
            return Err("--serve is supported only with --platform web".to_string());
        }
        let document = Arc::new(RwLock::new(document));
        let revision = Arc::new(AtomicU64::new(0));
        start_live_source_watcher(
            project_root,
            source_path,
            platform,
            width,
            height,
            dark_mode,
            Arc::clone(&document),
            Arc::clone(&revision),
            Arc::clone(&runtime),
            entry_path.clone(),
        )?;
        let event_handler = create_ui_event_dispatcher(Arc::clone(&runtime), Arc::clone(&document));
        lumex_ui_renderer::web_renderer::serve_web_live_with_event_handler(
            document,
            revision,
            port,
            event_handler,
        )?;
    } else {
        return Err("choose --serve, --run, or --output".to_string());
    }
    Ok(())
}

fn compile_project_ui(
    source: &str,
    platform: TargetPlatform,
    width: f32,
    height: f32,
    dark_mode: bool,
) -> Result<UiDocument, String> {
    let contracts = sdk_widget_contracts()?;
    compile_ui_with_contracts(source, platform, width, height, dark_mode, &contracts)
}

fn load_ui_document(
    source_path: &Path,
    platform: TargetPlatform,
    width: f32,
    height: f32,
    dark_mode: bool,
) -> Result<UiDocument, String> {
    let source = fs::read_to_string(source_path)
        .map_err(|error| format!("cannot read '{}': {error}", source_path.display()))?;
    let expanded = expand_ui_components(&source, source_path)?;
    compile_project_ui(&expanded, platform, width, height, dark_mode)
}

fn load_project_runtime(root: &Path, entry_path: &Path) -> Result<ProjectRuntime, String> {
    let source = fs::read_to_string(entry_path).map_err(|error| {
        format!(
            "cannot read Lumex entry '{}': {error}",
            entry_path.display()
        )
    })?;
    let modules = collect_project_modules(root)?;
    ProjectRuntime::from_project(&source, &modules).map_err(|error| {
        format!(
            "cannot initialize Lumex UI runtime from '{}': {error}",
            entry_path.display()
        )
    })
}

fn collect_project_modules(root: &Path) -> Result<HashMap<String, String>, String> {
    fn visit(
        root: &Path,
        directory: &Path,
        modules: &mut HashMap<String, String>,
    ) -> Result<(), String> {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("cannot read '{}': {error}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                format!("cannot read an entry in '{}': {error}", directory.display())
            })?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("cannot inspect '{}': {error}", path.display()))?;
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default();
                if matches!(name, ".git" | "target" | "build" | "dist" | "node_modules") {
                    continue;
                }
                visit(root, &path, modules)?;
            } else if path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lumex"))
            {
                let relative = path.strip_prefix(root).map_err(|error| {
                    format!("cannot resolve module path '{}': {error}", path.display())
                })?;
                let key = relative.to_string_lossy().replace('\\', "/");
                let source = fs::read_to_string(&path)
                    .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
                modules.insert(key, source);
            }
        }
        Ok(())
    }

    let mut modules = HashMap::new();
    visit(root, root, &mut modules)?;
    Ok(modules)
}

fn create_ui_event_dispatcher(
    runtime: Arc<Mutex<Option<ProjectRuntime>>>,
    document: Arc<RwLock<UiDocument>>,
) -> impl Fn(UiEvent) -> Result<BTreeMap<String, String>, String> + Send + Sync + 'static {
    move |event| {
        let state = {
            let mut runtime = runtime
                .lock()
                .map_err(|_| "Lumex app runtime lock was poisoned".to_string())?;
            let runtime = runtime.as_mut().ok_or_else(|| {
                format!(
                    "no Lumex app runtime is loaded to execute handler '{}'",
                    event.handler
                )
            })?;
            runtime.dispatch_ui_event(&event.handler, &event.payload)?
        };
        let mut document = document
            .write()
            .map_err(|_| "Lumex UI document lock was poisoned".to_string())?;
        apply_state_bindings(&mut document, &state)?;
        Ok(state)
    }
}

fn create_windows_event_handler<F>(dispatch: F) -> impl Fn(UiEvent) + Send + Sync + 'static
where
    F: Fn(UiEvent) -> Result<BTreeMap<String, String>, String> + Send + Sync + 'static,
{
    move |event| {
        if let Err(error) = dispatch(event) {
            eprintln!("lumex-ui: Windows event dispatch failed: {error}");
        }
    }
}

fn start_live_source_watcher(
    project_root: PathBuf,
    source_path: PathBuf,
    platform: TargetPlatform,
    width: f32,
    height: f32,
    dark_mode: bool,
    document: Arc<RwLock<UiDocument>>,
    revision: Arc<AtomicU64>,
    runtime: Arc<Mutex<Option<ProjectRuntime>>>,
    entry_path: Option<PathBuf>,
) -> Result<(), String> {
    let mut previous_snapshot = project_lumex_snapshot(&project_root)?;
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        let current_snapshot = match project_lumex_snapshot(&project_root) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                eprintln!("lumex-ui: cannot scan project sources for hot reload: {error}");
                continue;
            }
        };
        if current_snapshot == previous_snapshot {
            continue;
        }
        previous_snapshot = current_snapshot;

        let next_runtime = match entry_path.as_deref() {
            Some(entry_path) => {
                match load_project_runtime(&project_root, entry_path) {
                    Ok(runtime) => Some(runtime),
                    Err(error) => {
                        eprintln!("lumex-ui: app runtime reload failed; keeping the last valid UI: {error}");
                        continue;
                    }
                }
            }
            None => None,
        };
        match load_ui_document(&source_path, platform, width, height, dark_mode) {
            Ok(mut next_document) => {
                if let Some(next_runtime) = &next_runtime {
                    if let Err(error) =
                        apply_state_bindings(&mut next_document, &next_runtime.store_snapshot())
                    {
                        eprintln!(
                            "lumex-ui: UI state binding failed; keeping the last valid UI: {error}"
                        );
                        continue;
                    }
                }
                match document.write() {
                    Ok(mut current) => {
                        *current = next_document;
                        if let Some(next_runtime) = next_runtime {
                            match runtime.lock() {
                                Ok(mut current_runtime) => *current_runtime = Some(next_runtime),
                                Err(_) => {
                                    eprintln!(
                                    "lumex-ui: cannot reload app runtime because its lock was poisoned"
                                );
                                    break;
                                }
                            }
                        }
                        let next_revision = revision.fetch_add(1, Ordering::AcqRel) + 1;
                        println!(
                            "lumex-ui: hot reloaded .lumex sources (revision {next_revision})"
                        );
                    }
                    Err(_) => {
                        eprintln!(
                        "lumex-ui: cannot update live UI because its document lock was poisoned"
                    );
                        break;
                    }
                }
            }
            Err(error) => {
                eprintln!("lumex-ui: hot reload failed; keeping the last valid UI: {error}");
            }
        }
    });
    Ok(())
}

fn project_lumex_snapshot(root: &Path) -> Result<HashMap<PathBuf, u64>, String> {
    fn visit(directory: &Path, snapshot: &mut HashMap<PathBuf, u64>) -> Result<(), String> {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("cannot read '{}': {error}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                format!("cannot read an entry in '{}': {error}", directory.display())
            })?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("cannot inspect '{}': {error}", path.display()))?;
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default();
                if matches!(name, ".git" | "target" | "build" | "dist" | "node_modules") {
                    continue;
                }
                visit(&path, snapshot)?;
            } else if path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lumex"))
            {
                let contents = fs::read(&path)
                    .map_err(|error| format!("cannot read '{}': {error}", path.display()))?;
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                contents.hash(&mut hasher);
                snapshot.insert(path, hasher.finish());
            }
        }
        Ok(())
    }

    let mut snapshot = HashMap::new();
    visit(root, &mut snapshot)?;
    Ok(snapshot)
}

fn source_path_from_manifest(
    manifest_path: &std::path::Path,
    content: &str,
) -> Result<PathBuf, String> {
    let mut ui_source = None;
    let mut entry_source = None;
    for (line_number, line) in content.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "ui" => ui_source = Some(parse_manifest_string(value, line_number + 1)?),
            "entry" => entry_source = Some(parse_manifest_string(value, line_number + 1)?),
            _ => {}
        }
    }

    let relative_path = ui_source
        .or(entry_source)
        .ok_or("project manifest must declare `ui` or `entry`")?;
    let root = manifest_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    Ok(root.join(relative_path))
}

fn entry_path_from_manifest(
    manifest_path: &Path,
    content: &str,
) -> Result<Option<PathBuf>, String> {
    let mut entry_source = None;
    for (line_number, line) in content.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "entry" {
            entry_source = Some(parse_manifest_string(value.trim(), line_number + 1)?);
        }
    }
    let Some(relative_path) = entry_source else {
        return Ok(None);
    };
    let relative_path = PathBuf::from(relative_path);
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("manifest entry path must stay inside the project directory".to_string());
    }
    let root = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    Ok(Some(root.join(relative_path)))
}

fn parse_manifest_string(value: &str, line_number: usize) -> Result<String, String> {
    if value.starts_with('"') && value.ends_with('"') {
        return lumex_ui_renderer::ui_runtime::parse_string_literal(value)
            .map_err(|error| format!("manifest line {line_number}: invalid string: {error}"));
    }
    Err(format!(
        "manifest line {line_number}: expected a quoted path"
    ))
}

#[cfg(windows)]
fn build_windows_executable(
    source: &str,
    output_path: &Path,
    dark_mode: bool,
) -> Result<(), String> {
    if !output_path
        .extension()
        .and_then(|extension| extension.to_str())
        .map_or(false, |extension| extension.eq_ignore_ascii_case("exe"))
    {
        return Err("--build output must use the .exe extension".to_string());
    }

    let renderer_crate = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_dir = renderer_crate
        .parent()
        .ok_or("cannot locate the SDK target directory")?
        .join("target");
    let generated_root = target_dir.join("lumex-generated-apps");
    fs::create_dir_all(&generated_root)
        .map_err(|error| format!("cannot create SDK build directory: {error}"))?;

    let package_name = "lumex_generated_app";
    let project_dir = generated_root.join(package_name);
    let source_dir = project_dir.join("src");
    fs::create_dir_all(&source_dir)
        .map_err(|error| format!("cannot create generated app source directory: {error}"))?;

    let cargo_manifest = format!(
        "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nlumex-ui-renderer = {{ path = {} }}\n",
        toml_string_literal(&renderer_crate.to_string_lossy())
    );
    fs::write(project_dir.join("Cargo.toml"), cargo_manifest)
        .map_err(|error| format!("cannot write generated app manifest: {error}"))?;
    fs::write(
        source_dir.join("main.rs"),
        generated_windows_main(source, dark_mode),
    )
    .map_err(|error| format!("cannot write generated app entry point: {error}"))?;

    let status = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(project_dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target_dir)
        .current_dir(&renderer_crate)
        .status()
        .map_err(|error| format!("could not start Cargo for Windows app build: {error}"))?;
    if !status.success() {
        return Err(format!(
            "Cargo failed to build the Windows app (exit status {})",
            status
                .code()
                .map_or_else(|| "unknown".to_string(), |code| code.to_string())
        ));
    }

    let executable = target_dir
        .join("release")
        .join(format!("{package_name}.exe"));
    let output_parent = output_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(output_parent)
        .map_err(|error| format!("cannot create output directory: {error}"))?;
    fs::copy(&executable, output_path).map_err(|error| {
        format!(
            "cannot copy built executable to '{}': {error}",
            output_path.display()
        )
    })?;
    println!("Built Windows app into {}", output_path.display());
    Ok(())
}

#[cfg(not(windows))]
fn build_windows_executable(
    _source: &str,
    _output_path: &Path,
    _dark_mode: bool,
) -> Result<(), String> {
    Err("Windows executable builds can only run on Windows".to_string())
}

#[cfg(windows)]
fn generated_windows_main(source: &str, dark_mode: bool) -> String {
    format!(
        "#![windows_subsystem = \"windows\"]\n\nconst SOURCE: &str = {};\nconst DARK_MODE: bool = {dark_mode};\n\nfn main() {{\n    if let Err(error) = lumex_ui_renderer::windows_renderer::run(SOURCE, DARK_MODE) {{\n        eprintln!(\"Lumex Windows renderer: {{error}}\");\n        std::process::exit(1);\n    }}\n}}\n",
        format!("{source:?}")
    )
}

#[cfg(windows)]
fn toml_string_literal(value: &str) -> String {
    let mut literal = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\u{8}' => literal.push_str("\\b"),
            '\t' => literal.push_str("\\t"),
            '\n' => literal.push_str("\\n"),
            '\u{c}' => literal.push_str("\\f"),
            '\r' => literal.push_str("\\r"),
            character if character.is_control() => {
                let codepoint = character as u32;
                if codepoint <= 0xFFFF {
                    literal.push_str(&format!("\\u{codepoint:04X}"));
                } else {
                    literal.push_str(&format!("\\U{codepoint:08X}"));
                }
            }
            character => literal.push(character),
        }
    }
    literal.push('"');
    literal
}

struct UiComponent {
    body: Vec<(usize, String)>,
    origin: PathBuf,
    line: usize,
}

fn expand_ui_components(source: &str, source_path: &Path) -> Result<String, String> {
    let mut components = BTreeMap::new();
    let canonical = fs::canonicalize(source_path).unwrap_or_else(|_| source_path.to_path_buf());
    let mut active = vec![canonical.clone()];
    let mut visited = HashSet::new();
    visited.insert(canonical);
    collect_ui_components(
        source,
        source_path,
        &mut active,
        &mut visited,
        &mut components,
    )?;
    expand_source(source, &components)
}

fn collect_ui_components(
    source: &str,
    file_path: &Path,
    active: &mut Vec<PathBuf>,
    visited: &mut HashSet<PathBuf>,
    components: &mut BTreeMap<String, UiComponent>,
) -> Result<(), String> {
    let source_dir = file_path.parent().unwrap_or_else(|| Path::new("."));
    for (index, raw_line) in source.lines().enumerate() {
        let trimmed = raw_line.trim();
        let Some(import_path) = parse_import_path(trimmed).map_err(|error| {
            format!(
                "{}:{}: invalid import declaration: {error}",
                file_path.display(),
                index + 1
            )
        })?
        else {
            continue;
        };
        let resolved = source_dir.join(&import_path);
        if !resolved.is_file() {
            continue;
        }
        let canonical = fs::canonicalize(&resolved).map_err(|error| {
            format!(
                "{}:{}: cannot resolve import '{}': {error}",
                file_path.display(),
                index + 1,
                resolved.display()
            )
        })?;
        if active.contains(&canonical) {
            return Err(format!(
                "{}:{}: ui component import cycle through '{}'",
                file_path.display(),
                index + 1,
                resolved.display()
            ));
        }
        if !visited.insert(canonical.clone()) {
            continue;
        }
        let imported = fs::read_to_string(&resolved).map_err(|error| {
            format!(
                "{}:{}: cannot read import '{}': {error}",
                file_path.display(),
                index + 1,
                resolved.display()
            )
        })?;
        active.push(canonical);
        collect_ui_components(&imported, &resolved, active, visited, components)?;
        active.pop();
    }

    let lines = source.lines().collect::<Vec<_>>();
    let mut index = 0;
    while index < lines.len() {
        let (declaration_indent, content) = split_indent(lines[index]);
        let name = parse_ui_declaration(content)
            .map_err(|error| format!("{}:{}: {error}", file_path.display(), index + 1))?;
        let Some(name) = name else {
            index += 1;
            continue;
        };
        let declaration_line = index + 1;
        index += 1;
        let mut body = Vec::new();
        while index < lines.len() {
            let raw = lines[index];
            if raw.trim().is_empty() {
                body.push((0, String::new()));
                index += 1;
                continue;
            }
            let (indent, text) = split_indent(raw);
            if indent <= declaration_indent {
                break;
            }
            body.push((indent, text.to_string()));
            index += 1;
        }
        while body.last().is_some_and(|(_, text)| text.is_empty()) {
            body.pop();
        }
        if body.is_empty() {
            return Err(format!(
                "{}:{}: ui component '{name}' has an empty body",
                file_path.display(),
                declaration_line
            ));
        }
        let body_indent = body
            .iter()
            .filter(|(_, text)| !text.is_empty())
            .map(|(indent, _)| *indent)
            .min()
            .unwrap_or(declaration_indent + 4);
        let body = body
            .into_iter()
            .map(|(indent, text)| (indent.saturating_sub(body_indent), text))
            .collect::<Vec<_>>();
        let component = UiComponent {
            body,
            origin: file_path.to_path_buf(),
            line: declaration_line,
        };
        if let Some(existing) = components.get(&name) {
            return Err(format!(
                "{}:{}: ui component '{name}' is already defined at {}:{}",
                file_path.display(),
                declaration_line,
                existing.origin.display(),
                existing.line
            ));
        }
        components.insert(name, component);
    }
    Ok(())
}

fn parse_import_path(content: &str) -> Result<Option<String>, String> {
    let Some(rest) = content.strip_prefix("import ") else {
        return Ok(None);
    };
    let rest = rest.trim();
    if !rest.starts_with('"') {
        return Ok(None);
    }
    lumex_ui_renderer::ui_runtime::parse_string_literal(rest)
        .map(Some)
        .map_err(|error| format!("expected a quoted path: {error}"))
}

fn parse_ui_declaration(content: &str) -> Result<Option<String>, String> {
    let trimmed = content.trim();
    let rest = if let Some(rest) = trimmed.strip_prefix("pub ui ") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("ui ") {
        rest
    } else {
        return Ok(None);
    };
    let rest = rest.trim();
    let (name, parameters) = if let Some(position) = rest.find('(') {
        let name = rest[..position].trim();
        let arguments = rest[position..].trim();
        if !arguments.ends_with(')') {
            return Err(format!("invalid ui declaration '{trimmed}'"));
        }
        (name, Some(arguments[1..arguments.len() - 1].trim()))
    } else {
        (rest, None)
    };
    if !is_component_name(name) {
        return Err(format!("invalid ui component name '{name}'"));
    }
    if parameters.is_some_and(|parameters| !parameters.is_empty()) {
        return Err(format!(
            "ui component '{name}' declares parameters, which the renderer does not support yet"
        ));
    }
    Ok(Some(name.to_string()))
}

fn parse_component_reference(content: &str) -> Option<&str> {
    let content = content.trim();
    let (name, arguments) = if let Some(stripped) = content.strip_suffix(')') {
        let position = stripped.find('(')?;
        (&stripped[..position], Some(stripped[position + 1..].trim()))
    } else {
        (content, None)
    };
    if !is_component_name(name) {
        return None;
    }
    if arguments.is_some_and(|arguments| !arguments.is_empty()) {
        return None;
    }
    Some(name)
}

fn is_component_name(name: &str) -> bool {
    let mut characters = name.chars();
    matches!(characters.next(), Some(character) if character.is_ascii_uppercase())
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

fn expand_source(
    source: &str,
    components: &BTreeMap<String, UiComponent>,
) -> Result<String, String> {
    if components.is_empty() {
        return Ok(source.to_string());
    }
    let lines = source.lines().collect::<Vec<_>>();
    let mut output = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let raw = lines[index];
        let (indent, content) = split_indent(raw);
        if parse_ui_declaration(content)
            .map_err(|error| format!("line {}: {error}", index + 1))?
            .is_some()
        {
            let declaration_indent = indent;
            index += 1;
            while index < lines.len() {
                let line = lines[index];
                if line.trim().is_empty() {
                    index += 1;
                    continue;
                }
                let (line_indent, _) = split_indent(line);
                if line_indent <= declaration_indent {
                    break;
                }
                index += 1;
            }
            continue;
        }
        if let Some(name) = parse_component_reference(content) {
            if components.contains_key(name) {
                output.extend(expand_component(name, indent, components, &mut Vec::new())?);
                index += 1;
                continue;
            }
        }
        output.push(raw.to_string());
        index += 1;
    }
    Ok(output.join("\n"))
}

fn expand_component(
    name: &str,
    target_indent: usize,
    components: &BTreeMap<String, UiComponent>,
    stack: &mut Vec<String>,
) -> Result<Vec<String>, String> {
    if stack.iter().any(|active| active == name) {
        let chain = stack
            .iter()
            .cloned()
            .chain(std::iter::once(name.to_string()))
            .collect::<Vec<_>>()
            .join(" -> ");
        return Err(format!("ui component cycle: {chain}"));
    }
    let component = components
        .get(name)
        .ok_or_else(|| format!("ui component '{name}' is not defined"))?;
    stack.push(name.to_string());
    let mut output = Vec::new();
    for (indent, content) in &component.body {
        if content.is_empty() {
            output.push(String::new());
            continue;
        }
        if let Some(reference) = parse_component_reference(content) {
            if components.contains_key(reference) {
                output.extend(expand_component(
                    reference,
                    target_indent + indent,
                    components,
                    stack,
                )?);
                continue;
            }
        }
        output.push(format!("{}{}", " ".repeat(target_indent + indent), content));
    }
    stack.pop();
    Ok(output)
}

fn split_indent(line: &str) -> (usize, &str) {
    let indent = line.len() - line.trim_start_matches(' ').len();
    (indent, &line[indent..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_ui_path_overrides_program_entry() {
        let manifest_path = PathBuf::from("project/lumex.toml");
        let content = "[package]\nentry = \"lib/main.lumex\"\nui = \"lib/screens/home.lumex\"\n";
        assert_eq!(
            source_path_from_manifest(&manifest_path, content).unwrap(),
            PathBuf::from("project/lib/screens/home.lumex")
        );
    }

    fn temp_project(label: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "lumex-ui-components-{}-{label}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn expands_imported_ui_components_at_reference_indent() {
        let directory = temp_project("expand");
        fs::create_dir_all(directory.join("widgets")).unwrap();
        fs::write(
            directory.join("widgets/nav.lumex"),
            "module lumex_ide.widgets.nav\n\nui TopNav\n    Row\n        widgetId: \"nav\"\n        Text \"Hello\"\n            widgetId: \"nav-label\"\n",
        )
        .unwrap();
        let screen_path = directory.join("screen.lumex");
        let source = "module lumex_ide.screen\n\nimport \"widgets/nav.lumex\"\n\npub screen Demo\n    Column\n        widgetId: \"root\"\n        TopNav\n";
        fs::write(&screen_path, source).unwrap();

        let expanded = expand_ui_components(source, &screen_path).unwrap();

        assert!(expanded.contains("        Row\n            widgetId: \"nav\"\n            Text \"Hello\"\n                widgetId: \"nav-label\""));
        compile_project_ui(&expanded, TargetPlatform::Web, 640.0, 480.0, false)
            .expect("expanded screen satisfies contracts");
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn expands_nested_ui_components_and_keeps_contracts_valid() {
        let directory = temp_project("nested");
        fs::create_dir_all(directory.join("widgets")).unwrap();
        fs::write(
            directory.join("widgets/brand.lumex"),
            "module lumex_ide.widgets.brand\n\nui Brand\n    Text \"Brand\"\n        widgetId: \"brand\"\n",
        )
        .unwrap();
        fs::write(
            directory.join("widgets/nav.lumex"),
            "module lumex_ide.widgets.nav\n\nimport \"brand.lumex\"\n\nui TopNav\n    Row\n        widgetId: \"nav\"\n        Brand\n",
        )
        .unwrap();
        let screen_path = directory.join("screen.lumex");
        let source = "import \"widgets/nav.lumex\"\n\npub screen Demo\n    Column\n        widgetId: \"root\"\n        TopNav\n";
        fs::write(&screen_path, source).unwrap();

        let expanded = expand_ui_components(source, &screen_path).unwrap();

        assert!(expanded.contains("        Row\n            widgetId: \"nav\"\n            Text \"Brand\"\n                widgetId: \"brand\""));
        compile_project_ui(&expanded, TargetPlatform::Web, 640.0, 480.0, false)
            .expect("nested component screen satisfies contracts");
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn rejects_recursive_ui_component_references() {
        let directory = temp_project("cycle");
        fs::write(
            directory.join("loop.lumex"),
            "module lumex_ide.widgets.loop\n\nui Loop\n    Column\n        widgetId: \"loop\"\n        Loop\n",
        )
        .unwrap();
        let screen_path = directory.join("screen.lumex");
        let source = "import \"loop.lumex\"\n\npub screen Demo\n    Column\n        widgetId: \"root\"\n        Loop\n";
        fs::write(&screen_path, source).unwrap();

        let error = expand_ui_components(source, &screen_path).unwrap_err();

        assert!(error.contains("ui component cycle"));
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn project_compilation_enforces_sdk_widget_contracts() {
        let valid = r#"pub screen CatalogValidated
    text "Ready"
        widgetId: "status-label"
"#;
        compile_project_ui(valid, TargetPlatform::Web, 640.0, 480.0, false)
            .expect("catalog-valid screen");

        let missing_required = r#"pub screen MissingId
    text "Ready"
"#;
        assert!(
            compile_project_ui(missing_required, TargetPlatform::Web, 640.0, 480.0, false)
                .unwrap_err()
                .contains("missing required property 'widgetId'")
        );

        let unknown_property = r#"pub screen UnknownProperty
    text "Ready"
        widgetId: "status-label"
        notARealProperty: true
"#;
        assert!(
            compile_project_ui(unknown_property, TargetPlatform::Web, 640.0, 480.0, false)
                .unwrap_err()
                .contains("unknown property 'notARealProperty'")
        );

        let unknown_event = r#"pub screen UnknownEvent
    button "Continue"
        widgetId: "continue-action"
        onTap: continueFlow
        onNotARealEvent: ignore
"#;
        assert!(
            compile_project_ui(unknown_event, TargetPlatform::Web, 640.0, 480.0, false)
                .unwrap_err()
                .contains("unknown event 'onNotARealEvent'")
        );

        let partially_documented_widget = r#"pub screen DocumentedPartially
    AlignTransition
        widgetId: "alignment-transition"
        alignment: "center"
        onTransitionStart: handleTransition
"#;
        compile_project_ui(
            partially_documented_widget,
            TargetPlatform::Web,
            640.0,
            480.0,
            false,
        )
        .expect("catalog entries without member schemas allow dynamic members");
    }

    #[test]
    fn lumex_source_snapshot_detects_nested_edits_and_ignores_other_files() {
        let directory = temp_project("snapshot");
        let nested = directory.join("lib/frontend/widgets");
        fs::create_dir_all(&nested).unwrap();
        let source_path = nested.join("panel.lumex");
        fs::write(&source_path, "ui Panel\n").unwrap();
        fs::write(directory.join("README.md"), "Initial").unwrap();

        let initial = project_lumex_snapshot(&directory).unwrap();
        fs::write(directory.join("README.md"), "Updated").unwrap();
        assert_eq!(initial, project_lumex_snapshot(&directory).unwrap());
        fs::write(&source_path, "ui Panel\n    Text \"Updated\"\n").unwrap();
        assert_ne!(initial, project_lumex_snapshot(&directory).unwrap());

        fs::remove_dir_all(&directory).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn generated_windows_main_escapes_source_and_sets_dark_mode() {
        let generated = generated_windows_main("screen \"Home\"\n", true);

        assert!(generated.contains("const SOURCE: &str = \"screen \\\"Home\\\"\\n\";"));
        assert!(generated.contains("const DARK_MODE: bool = true;"));
    }

    #[cfg(windows)]
    #[test]
    fn cargo_manifest_escapes_windows_paths() {
        let literal = toml_string_literal(r#"D:\Lumex "SDK"\ui-renderer"#);

        assert_eq!(literal, r#""D:\\Lumex \"SDK\"\\ui-renderer""#);
    }
}

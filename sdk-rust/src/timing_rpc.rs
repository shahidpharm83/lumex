use crate::timed_hot_reload::StepTimingReport;

pub fn escape_json_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn serialize_timing_notification(method: &str, report: &StepTimingReport) -> String {
    let method_name = if method.trim().is_empty() {
        "lumex.hotReload.timing"
    } else {
        method.trim()
    };
    format!(
        r#"{{"jsonrpc":"2.0","method":"{}","params":{{"build_ms":{},"push_ms":{},"broadcast_ms":{},"total_ms":{},"build_output":"{}","reload_detail":"{}"}}}}"#,
        escape_json_str(method_name),
        report.build_ms,
        report.push_ms,
        report.broadcast_ms,
        report.total_ms,
        escape_json_str(&report.build_output),
        escape_json_str(&report.reload_detail),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> StepTimingReport {
        StepTimingReport {
            build_ms: 140,
            push_ms: 38,
            broadcast_ms: 24,
            total_ms: 202,
            build_output: "ui.lxb built cleanly".to_string(),
            reload_detail: "build=140 ms | push=38 ms | broadcast=24 ms | total=202 ms".to_string(),
        }
    }

    #[test]
    fn serializes_timing_notification_without_id() {
        let text = serialize_timing_notification("", &report());
        assert!(text.starts_with("{\"jsonrpc\":\"2.0\""));
        assert!(text.contains("\"method\":\"lumex.hotReload.timing\""));
        assert!(text.contains("\"build_ms\":140"));
        assert!(text.contains("\"push_ms\":38"));
        assert!(text.contains("\"broadcast_ms\":24"));
        assert!(text.contains("\"total_ms\":202"));
        assert!(!text.contains("\"id\""));
    }

    #[test]
    fn escapes_build_output() {
        let mut value = report();
        value.build_output = "line one\nline two \"quoted\"".to_string();
        let text = serialize_timing_notification("lumex.hotReload.timing", &value);
        assert!(text.contains("line one\\nline two \\\"quoted\\\""));
    }
}

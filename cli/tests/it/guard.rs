use std::fs;
use std::process::ExitCode;

use jiff::ZonedDateTime;
use serde_json::{Value, json as value};

use crate::support::{
    Broken, Outcome, SHIPPED, SHIPPED_YAML, bash, binary, config, json, run, shipped_guard,
};

#[test]
fn antigravity_passes_other_tools() {
    let payload = r#"{"toolCall":{"name":"read_file","args":{"CommandLine":"ls"}}}"#;
    let (code, out) = shipped_guard("antigravity", payload).unwrap();
    assert_eq!(
        (code, out.as_str()),
        (ExitCode::SUCCESS, "{\"decision\":\"allow\"}\n"),
        "pass"
    );
}

#[test]
fn bad_input_denies() {
    for stdin in ["", "{oops", "null"] {
        let out = shipped_guard("claude", stdin).unwrap().1;
        assert!(
            out.contains("\"permissionDecision\":\"deny\""),
            "{stdin}: {out}"
        );
    }
    let mut output = Vec::new();
    let code = run(
        &["--config", SHIPPED, "guard", "codex"],
        &mut Broken,
        &mut output,
    );
    assert_eq!(code, ExitCode::SUCCESS, "read failure exits 0");
    assert!(
        String::from_utf8(output).unwrap().contains("broken"),
        "read failure denies"
    );
}

#[test]
fn claude_passes_other_tools_silently() {
    let payload = r#"{"tool_name":"Read","tool_input":{"file_path":"x"}}"#;
    assert_eq!(
        shipped_guard("claude", payload).unwrap(),
        (ExitCode::SUCCESS, String::new()),
        "silent"
    );
}

#[test]
fn claude_rewrites_with_cwd_file() {
    let shipped = fs::canonicalize(SHIPPED).unwrap().display().to_string();
    let command = command_of(&shipped_guard("claude", &bash("ls")).unwrap().1).unwrap();
    let first = command.lines().next().unwrap_or_default();
    assert!(first.starts_with("command '/"), "{first}");
    assert!(
        first.contains(&format!("' --config '{shipped}' run 'ls' '")),
        "{first}"
    );
    assert!(first.contains("/ce-cwd-"), "{first}");
}

#[test]
fn codex_rewrites_without_cwd_file() {
    let command = command_of(&shipped_guard("codex", &bash("ls")).unwrap().1).unwrap();
    assert!(command.ends_with(" run 'ls'"), "{command}");
}

fn command_of(out: &str) -> Outcome<String> {
    let value = json(out)?;
    let text = value
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(|item| item.as_str())
        .ok_or("no command")?;
    Ok(text.to_owned())
}

#[test]
fn logs_are_otel_records() {
    let zone = [("TZ", "Asia/Shanghai")];
    let warn: u8 = 13;
    let loud = binary(&["--config", SHIPPED, "guard", "claude"], "{oops", &zone).unwrap();
    assert!(loud.status.success(), "exit 0");
    let record = json(&String::from_utf8(loud.stderr).unwrap()).unwrap();
    let time = record
        .get("time")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let zoned: ZonedDateTime = time.parse().unwrap();
    let nanos = zoned.timestamp().as_nanosecond().to_string();
    assert!(time.ends_with("+08:00[Asia/Shanghai]"), "{time}");
    assert_eq!(
        record,
        value!({
            "timeUnixNano": nanos,
            "time": time,
            "severityNumber": warn,
            "severityText": "WARN",
            "body": "guard hook 失败，按拒绝处理",
            "attributes": {"error": "hook 输入不是合法 JSON：key must be a string at line 1 column 2"},
            "scope": {"name": "cli::guard"}
        }),
        "record"
    );
}

#[test]
fn logs_off_is_silent() {
    let yaml = SHIPPED_YAML.replace("log_level: warn", "log_level: off");
    let quiet = config("off.yaml", &yaml).unwrap();
    let silent = binary(&["--config", &quiet, "guard", "claude"], "{oops", &[]).unwrap();
    assert_eq!(String::from_utf8(silent.stderr).unwrap(), "", "off");
}

#[test]
fn write_failure_exits_one() {
    let input = bash("ls");
    let code = run(
        &["--config", SHIPPED, "guard", "claude"],
        &mut input.as_bytes(),
        &mut Broken,
    );
    assert_eq!(code, ExitCode::from(1), "write failure");
}

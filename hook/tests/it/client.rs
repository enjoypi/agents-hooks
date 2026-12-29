use hook::client::{Protocol, antigravity, claude, codex};
use serde_json::{Value, json};

use crate::support::{Outcome, parsed};

#[test]
fn antigravity_outputs() {
    let protocol = antigravity();
    let call = protocol
        .parse(json!({"toolCall": {"name": "run_command", "args": {"CommandLine": "ls"}}}))
        .unwrap();
    assert_eq!(
        parsed(&protocol.pass().unwrap()).unwrap(),
        json!({"decision": "allow"}),
        "pass"
    );
    assert_eq!(
        parsed(&protocol.rewrite(call, "x")).unwrap(),
        json!({"decision": "allow", "overwrite": {"CommandLine": "x"}}),
        "rewrite"
    );
    assert_eq!(
        parsed(&protocol.deny("r")).unwrap(),
        json!({"decision": "deny", "reason": "r"}),
        "deny"
    );
}

#[test]
fn antigravity_parses_run_command() {
    let protocol = antigravity();
    let call = protocol
        .parse(json!({"toolCall": {
            "name": "run_command",
            "args": {"CommandLine": "ls", "BypassSandbox": true}
        }}))
        .unwrap();
    assert_eq!((call.tool(), call.command()), ("run_command", "ls"), "full");
    let other = protocol
        .parse(json!({"toolCall": {"name": "read_file"}}))
        .unwrap();
    assert_eq!(
        (other.tool(), other.command()),
        ("read_file", ""),
        "other tool"
    );
    for payload in [
        json!([]),
        json!({}),
        json!({"toolCall": {"args": {"CommandLine": "ls"}}}),
        json!({"toolCall": {"name": "run_command"}}),
        json!({"toolCall": {"name": "run_command", "args": {"CommandLine": true}}}),
    ] {
        assert!(protocol.parse(payload.clone()).is_none(), "{payload}");
    }
    assert_eq!(protocol.shell_tool(), "run_command", "shell tool");
    assert!(!protocol.keep_cwd(), "antigravity does not keep cwd");
}

fn bash_call() -> Value {
    json!({"tool_name": "Bash", "tool_input": {"command": "ls", "description": "d"}})
}

#[test]
fn claude_rewrites_bash_and_keeps_cwd() {
    assert_eq!(family(claude()).unwrap(), family_expected(), "claude");
    assert!(claude().keep_cwd(), "claude keeps cwd");
}

#[test]
fn codex_follows_claude_without_cwd() {
    assert_eq!(family(codex()).unwrap(), family_expected(), "codex");
    assert!(!codex().keep_cwd(), "codex does not keep cwd");
}

fn family(protocol: &dyn Protocol) -> Outcome<Value> {
    let call = protocol.parse(bash_call()).ok_or("bash call")?;
    let other = protocol
        .parse(json!({"tool_name": "Read", "tool_input": "x"}))
        .ok_or("other call")?;
    Ok(json!({
        "parse": [call.tool(), call.command()],
        "other": [other.tool(), other.command()],
        "shell": protocol.shell_tool(),
        "pass": protocol.pass(),
        "rewrite": parsed(&protocol.rewrite(call, "x"))?,
        "deny": parsed(&protocol.deny("r"))?,
    }))
}

fn family_expected() -> Value {
    json!({
        "parse": ["Bash", "ls"],
        "other": ["Read", ""],
        "shell": "Bash",
        "pass": null,
        "rewrite": {"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow",
            "updatedInput": {"command": "x", "description": "d"}
        }},
        "deny": {"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": "r"
        }},
    })
}

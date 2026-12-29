use hook::client::{Protocol, antigravity, claude, codex};
use hook::deny::Rule;
use hook::policy::{Context, decide};
use hook::wrap::Runner;
use serde_json::{Value, from_value, json};

use crate::support::{Outcome, parsed};

fn bash(command: &str) -> Value {
    json!({"tool_name": "Bash", "tool_input": {"command": command}})
}

#[test]
fn claude_rewrites_with_cwd_file() {
    let command = updated(
        run(claude(), bash("git status"), &["^rm"])
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    assert_eq!(
        command,
        "__ce() { command '/r/clean-bash' 'git status' '/t/x y'; \
         set -- \"$?\"; if [ ! -L '/t/x y' ] && [ -O '/t/x y' ]; then . '/t/x y'; command rm -f '/t/x y'; fi; \
         unset -f __ce; return \"$1\"; }; __ce",
        "outer"
    );
    assert!(!command.contains('<'), "no stdin redirect");
}

#[test]
fn codex_rewrites_without_cwd_file() {
    assert_eq!(
        updated(run(codex(), bash("ls"), &[]).unwrap().as_ref()).unwrap(),
        "command '/r/clean-bash' 'ls'",
        "no cwd file"
    );
}

#[test]
fn default_config_is_not_forwarded() {
    let wrapper = Runner::new("/r/clean-bash", "/t/x y".to_owned());
    let protocol = codex();
    let out = decide(
        protocol.parse(bash("ls")).unwrap(),
        Context::new(protocol, &[], &wrapper),
    )
    .unwrap()
    .unwrap_or_default();
    assert_eq!(
        updated(Some(&parsed(&out).unwrap())).unwrap(),
        "command '/r/clean-bash' 'ls'",
        "no config"
    );
}

#[test]
fn empty_command_passes() {
    assert_eq!(run(claude(), bash(""), &["("]).unwrap(), None, "claude");
    assert_eq!(
        run(
            antigravity(),
            json!({"toolCall": {"name": "run_command", "args": {"CommandLine": ""}}}),
            &[]
        )
        .unwrap(),
        Some(json!({"decision": "allow"})),
        "antigravity"
    );
}

#[test]
fn first_matching_rule_denies_any_tool() {
    let deny = Some(json!({"decision": "deny", "reason": "r1"}));
    let payload = json!({"toolCall": {"name": "run_command", "args": {"CommandLine": "rm x"}}});
    assert_eq!(
        run(antigravity(), payload, &["^ls", "^rm", "rm"]).unwrap(),
        deny,
        "first"
    );
    let other = json!({"toolCall": {"name": "read_file", "args": {"CommandLine": "rm x"}}});
    assert_eq!(
        run(antigravity(), other, &["^ls", "^rm"]).unwrap(),
        deny,
        "any tool"
    );
}

#[test]
fn invalid_pattern_fails() {
    let list = rules(&["("]).unwrap();
    let wrapper = runner();
    let context = Context::new(claude(), &list, &wrapper);
    assert!(
        decide(claude().parse(bash("ls")).unwrap(), context).is_err(),
        "bad regex"
    );
}

#[test]
fn non_ascii_patterns_match_utf8() {
    let deny = Some(json!({"decision": "deny", "reason": "r0"}));
    for (command, pattern) in [
        ("echo 中文", "中文$"),
        ("echo 文", "^echo [中文]$"),
        ("é", "^.$"),
    ] {
        let payload = json!({"toolCall": {"name": "x", "args": {"CommandLine": command}}});
        assert_eq!(
            run(antigravity(), payload, &[pattern]).unwrap(),
            deny,
            "{pattern}"
        );
    }
}

#[test]
fn other_tools_pass() {
    let payload = json!({"tool_name": "Read", "tool_input": {"command": "ls"}});
    assert_eq!(run(claude(), payload, &["^rm"]).unwrap(), None, "read");
}

fn rules(patterns: &[&str]) -> Outcome<Vec<Rule>> {
    let list: Vec<Value> = patterns
        .iter()
        .enumerate()
        .map(|(index, pattern)| json!({"pattern": pattern, "reason": format!("r{index}")}))
        .collect();
    Ok(from_value(Value::Array(list))?)
}

fn run(protocol: &dyn Protocol, payload: Value, patterns: &[&str]) -> Outcome<Option<Value>> {
    let list = rules(patterns)?;
    let wrapper = runner();
    let out = decide(
        protocol.parse(payload).ok_or("invalid payload")?,
        Context::new(protocol, &list, &wrapper),
    )?;
    out.map(|text| parsed(&text)).transpose()
}

fn runner() -> Runner {
    Runner::new("/r/clean-bash", "/t/x y".to_owned())
}

#[test]
fn unicode_word_boundary() {
    let payload = json!({"toolCall": {"name": "x", "args": {"CommandLine": "中pip"}}});
    assert_eq!(
        run(antigravity(), payload, &[r"\bpip"]).unwrap(),
        Some(json!({"decision": "allow"})),
        "CJK is a word char"
    );
}

fn updated(out: Option<&Value>) -> Outcome<String> {
    let text = out
        .and_then(|value| value.pointer("/hookSpecificOutput/updatedInput/command"))
        .and_then(Value::as_str)
        .ok_or("no updated command")?;
    Ok(text.to_owned())
}

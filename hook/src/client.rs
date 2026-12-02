use core::fmt::Debug;

use serde_json::{Map, Value};

const ALLOW: &str = "allow";
const DENY: &str = "deny";

#[derive(Debug)]
struct Antigravity;

impl Protocol for Antigravity {
    fn deny(&self, reason: &str) -> String {
        object(vec![("decision", DENY.into()), ("reason", reason.into())]).to_string()
    }

    fn keep_cwd(&self) -> bool {
        false
    }

    fn parse(&self, mut payload: Value) -> ToolCall {
        let mut call = take_object(payload.get_mut("toolCall"));
        let tool = text(call.get("name"));
        ToolCall::new(tool, take_object(call.get_mut("args")), "CommandLine")
    }

    fn pass(&self) -> Option<String> {
        Some(object(vec![("decision", ALLOW.into())]).to_string())
    }

    fn rewrite(&self, _call: ToolCall, command: &str) -> String {
        let overwrite = object(vec![("CommandLine", command.into())]);
        object(vec![("decision", ALLOW.into()), ("overwrite", overwrite)]).to_string()
    }

    fn shell_tool(&self) -> &'static str {
        "run_command"
    }
}

#[derive(Debug)]
struct Claude;

impl Protocol for Claude {
    fn deny(&self, reason: &str) -> String {
        claude_output(vec![
            ("permissionDecision", DENY.into()),
            ("permissionDecisionReason", reason.into()),
        ])
    }

    fn keep_cwd(&self) -> bool {
        true
    }

    fn parse(&self, mut payload: Value) -> ToolCall {
        let tool = text(payload.get("tool_name"));
        ToolCall::new(tool, take_object(payload.get_mut("tool_input")), "command")
    }

    fn pass(&self) -> Option<String> {
        None
    }

    fn rewrite(&self, call: ToolCall, command: &str) -> String {
        let mut input = call.input;
        *input.entry("command").or_insert(Value::Null) = command.into();
        claude_output(vec![
            ("permissionDecision", ALLOW.into()),
            ("updatedInput", Value::Object(input)),
        ])
    }

    fn shell_tool(&self) -> &'static str {
        "Bash"
    }
}

#[derive(Debug)]
struct Codex;

impl Protocol for Codex {
    fn deny(&self, reason: &str) -> String {
        Claude.deny(reason)
    }

    fn keep_cwd(&self) -> bool {
        false
    }

    fn parse(&self, payload: Value) -> ToolCall {
        Claude.parse(payload)
    }

    fn pass(&self) -> Option<String> {
        Claude.pass()
    }

    fn rewrite(&self, call: ToolCall, command: &str) -> String {
        Claude.rewrite(call, command)
    }

    fn shell_tool(&self) -> &'static str {
        Claude.shell_tool()
    }
}

pub trait Protocol: Debug {
    fn deny(&self, reason: &str) -> String;
    fn keep_cwd(&self) -> bool;
    fn parse(&self, payload: Value) -> ToolCall;
    fn pass(&self) -> Option<String>;
    fn rewrite(&self, call: ToolCall, command: &str) -> String;
    fn shell_tool(&self) -> &'static str;
}

#[derive(Debug)]
pub struct ToolCall {
    command: String,
    input: Map<String, Value>,
    tool: String,
}

impl ToolCall {
    #[must_use = "pure function"]
    pub fn command(&self) -> &str {
        &self.command
    }

    fn new(tool: String, input: Map<String, Value>, key: &str) -> Self {
        let command = text(input.get(key));
        Self {
            command,
            input,
            tool,
        }
    }

    #[must_use = "pure function"]
    pub fn tool(&self) -> &str {
        &self.tool
    }
}

#[must_use = "pure function"]
pub fn antigravity() -> &'static dyn Protocol {
    &Antigravity
}

#[must_use = "pure function"]
pub fn claude() -> &'static dyn Protocol {
    &Claude
}

fn claude_output(mut entries: Vec<(&str, Value)>) -> String {
    entries.insert(0, ("hookEventName", "PreToolUse".into()));
    object(vec![("hookSpecificOutput", object(entries))]).to_string()
}

#[must_use = "pure function"]
pub fn codex() -> &'static dyn Protocol {
    &Codex
}

fn object(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn take_object(value: Option<&mut Value>) -> Map<String, Value> {
    match value.map(Value::take) {
        Some(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

fn text(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or_default().to_owned()
}

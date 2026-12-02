use regex::Error;

use crate::client::{Protocol, ToolCall};
use crate::deny::{Rule, Rules};
use crate::wrap::Runner;

#[derive(Clone, Copy, Debug)]
pub struct Context<'call> {
    protocol: &'call dyn Protocol,
    rules: &'call [Rule],
    runner: &'call Runner,
}

impl<'call> Context<'call> {
    #[must_use = "pure function"]
    pub const fn new(
        protocol: &'call dyn Protocol,
        rules: &'call [Rule],
        runner: &'call Runner,
    ) -> Self {
        Self {
            protocol,
            rules,
            runner,
        }
    }
}

pub fn decide(call: ToolCall, context: Context<'_>) -> Result<Option<String>, Error> {
    let protocol = context.protocol;
    if call.command().is_empty() {
        return Ok(protocol.pass());
    }
    if let Some(reason) = Rules::new(context.rules)?.reason(call.command()) {
        return Ok(Some(protocol.deny(reason)));
    }
    if call.tool() != protocol.shell_tool() {
        return Ok(protocol.pass());
    }
    let command = context.runner.wrap(call.command(), protocol);
    Ok(Some(protocol.rewrite(call, &command)))
}

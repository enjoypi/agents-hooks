use core::hash::{BuildHasher as _, Hasher as _};
use std::env;
use std::hash::RandomState;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use hook::client::Protocol;
use hook::policy::{Context, decide};
use hook::wrap::Runner;
use serde_json::{Value, from_slice};
use tracing::dispatcher::with_default;
use tracing::warn;

use crate::args::CLEAN;
use crate::config::{self, Settings};
use crate::{emit, log};

const BLOCKED: u8 = 2;

const FAILED: &str = "guard hook 失败，按拒绝处理";

const INVALID: &str = "hook 输入无效";

#[derive(Clone, Copy)]
pub(crate) struct Invocation<'arg> {
    config: Option<&'arg Path>,
    program: &'arg str,
}

impl<'arg> Invocation<'arg> {
    pub(crate) const fn new(program: &'arg str, config: Option<&'arg Path>) -> Self {
        Self { config, program }
    }
}

pub(crate) struct Streams<'io> {
    stdin: &'io mut dyn Read,
    stdout: &'io mut dyn Write,
}

impl<'io> Streams<'io> {
    pub(crate) fn into_stdout(self) -> &'io mut dyn Write {
        self.stdout
    }

    pub(crate) fn new(stdin: &'io mut dyn Read, stdout: &'io mut dyn Write) -> Self {
        Self { stdin, stdout }
    }
}

fn clean_program(guard: &str) -> String {
    if !guard.contains('/') {
        return CLEAN.to_owned();
    }
    Path::new(guard).with_file_name(CLEAN).display().to_string()
}

fn cwd_file(prefix: &str) -> String {
    let random = RandomState::new().build_hasher().finish();
    env::temp_dir()
        .join(format!("{prefix}{random:016x}"))
        .display()
        .to_string()
}

fn evaluate(
    protocol: &dyn Protocol,
    context: Context<'_>,
    input: Result<Vec<u8>, String>,
) -> Result<Option<String>, String> {
    let payload: Value = from_slice(&input?).map_err(|err| format!("{INVALID}：{err}"))?;
    let call = protocol.parse(payload).ok_or(INVALID)?;
    decide(call, context).map_err(|err| err.to_string())
}

pub(crate) fn guard(
    protocol: &dyn Protocol,
    invocation: Invocation<'_>,
    streams: Streams<'_>,
) -> ExitCode {
    let Streams { stdin, stdout } = streams;
    let input = read(stdin);
    let output = config::load(invocation.config).and_then(|settings| {
        let wrapper = runner(&settings, invocation);
        let context = Context::new(protocol, settings.deny(), &wrapper);
        with_default(&log::dispatch(settings.level()), || {
            evaluate(protocol, context, input).inspect_err(|err| warn!(error = %err, "{FAILED}"))
        })
    });
    let text = output.unwrap_or_else(|err| Some(protocol.deny(&format!("{FAILED}：{err}"))));
    match text.map_or(Ok(()), |line| writeln!(stdout, "{line}")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => emit(BLOCKED, &writeln!(io::stderr().lock(), "{FAILED}：{err}")),
    }
}

fn read(stdin: &mut dyn Read) -> Result<Vec<u8>, String> {
    let mut input = Vec::new();
    stdin
        .read_to_end(&mut input)
        .map(drop)
        .map_err(|err| err.to_string())?;
    Ok(input)
}

fn runner(settings: &Settings, invocation: Invocation<'_>) -> Runner {
    Runner::new(
        &clean_program(invocation.program),
        cwd_file(settings.cwd_file_prefix()),
    )
}

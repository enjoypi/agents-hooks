use core::hash::{BuildHasher as _, Hasher as _};
use std::env;
use std::hash::RandomState;
use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

use hook::client::Protocol;
use hook::policy::{Context, decide};
use hook::wrap::Runner;
use serde_json::{Value, from_slice};
use tracing::dispatcher::with_default;
use tracing::warn;

use crate::args::{config_path, exe};
use crate::config::{self, Settings};
use crate::{emit, log};

const FAILED: &str = "guard hook 失败，按拒绝处理";

const INVALID: &str = "hook 输入不是合法 JSON";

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
    stdin: &mut dyn Read,
) -> Result<Option<String>, String> {
    let mut input = Vec::new();
    stdin
        .read_to_end(&mut input)
        .map(drop)
        .map_err(|err| err.to_string())?;
    let payload: Value = from_slice(&input).map_err(|err| format!("{INVALID}：{err}"))?;
    if payload.is_null() {
        return Err(INVALID.to_owned());
    }
    decide(protocol.parse(payload), context).map_err(|err| err.to_string())
}

pub(crate) fn guard(
    protocol: &dyn Protocol,
    config: Option<&Path>,
    streams: Streams<'_>,
) -> ExitCode {
    let Streams { stdin, stdout } = streams;
    let output = config::load(&config_path(config)).and_then(|settings| {
        let wrapper = runner(&settings, config);
        let context = Context::new(protocol, settings.deny(), &wrapper);
        with_default(&log::dispatch(settings.level()), || {
            evaluate(protocol, context, stdin).inspect_err(|err| warn!(error = %err, "{FAILED}"))
        })
    });
    let text = output.unwrap_or_else(|err| Some(protocol.deny(&format!("{FAILED}：{err}"))));
    emit(0, &text.map_or(Ok(()), |line| writeln!(stdout, "{line}")))
}

fn runner(settings: &Settings, explicit: Option<&Path>) -> Runner {
    let forwarded = explicit.map(|_| settings.path().display().to_string());
    Runner::new(
        &exe().display().to_string(),
        forwarded.as_deref(),
        cwd_file(settings.cwd_file_prefix()),
    )
}

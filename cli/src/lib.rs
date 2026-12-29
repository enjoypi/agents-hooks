extern crate alloc;

mod args;
mod config;
mod guard;
mod install;
mod log;
mod shell;
mod xdg;

use std::env;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{Error, Parser as _};
use hook::client::{antigravity, claude, codex};

use crate::args::{Action, CLEAN, CLEAN_VERSION_ENV, GuardArgs};
use crate::guard::{Invocation, Streams};

const USAGE: u8 = 2;

#[expect(clippy::expect_used, reason = "clap exit codes are 0 or 2")]
fn clap_code(err: &Error) -> u8 {
    u8::try_from(err.exit_code()).expect("clap exit code fits u8")
}

#[must_use = "exit code"]
pub fn clean_bash(args: Vec<OsString>) -> ExitCode {
    if args.len() < 2 && env::var_os(CLEAN_VERSION_ENV).is_some() {
        let version = env!("CARGO_PKG_VERSION");
        return emit(0, &writeln!(io::stdout().lock(), "{CLEAN} {version}"));
    }
    let collected: Result<Vec<String>, OsString> = args
        .into_iter()
        .skip(1)
        .map(OsString::into_string)
        .collect();
    let mut texts = collected.unwrap_or_default().into_iter();
    let (command, file, extra) = (texts.next(), texts.next(), texts.next());
    match (command, extra) {
        (Some(script), None) => shell::run(&script, file.as_deref()),
        _ => emit(
            USAGE,
            &writeln!(io::stderr().lock(), "用法：{CLEAN} <命令> [cwd 文件]"),
        ),
    }
}

pub(crate) fn emit(code: u8, written: &io::Result<()>) -> ExitCode {
    ExitCode::from(code.max(u8::from(written.is_err())))
}

fn execute(args: GuardArgs, program: &str, streams: Streams<'_>) -> ExitCode {
    let (config, action) = args.into_parts();
    let invocation = Invocation::new(program, config.as_deref());
    let protocol = match action {
        Action::Antigravity => antigravity(),
        Action::Claude => claude(),
        Action::Codex => codex(),
        Action::Install { dir } => {
            return install::install(dir.as_deref(), streams.into_stdout());
        }
    };
    guard::guard(protocol, invocation, streams)
}

pub fn guard_bash(args: Vec<OsString>, stdin: &mut dyn Read, stdout: &mut dyn Write) -> ExitCode {
    let program = args
        .first()
        .map_or_else(String::new, |arg| arg.to_string_lossy().into_owned());
    match GuardArgs::try_parse_from(args) {
        Ok(parsed) => execute(parsed, &program, Streams::new(stdin, stdout)),
        Err(err) => rejected(&err),
    }
}

fn rejected(err: &Error) -> ExitCode {
    emit(clap_code(err), &err.print())
}

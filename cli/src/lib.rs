extern crate alloc;

mod args;
mod config;
mod guard;
mod install;
mod log;
mod shell;
mod xdg;

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::{Error, Parser as _};
use hook::client::{antigravity, claude, codex};

use crate::args::{Action, CleanArgs, GuardArgs};
use crate::guard::{Invocation, Streams};

#[expect(clippy::expect_used, reason = "clap exit codes are 0 or 2")]
fn clap_code(err: &Error) -> u8 {
    u8::try_from(err.exit_code()).expect("clap exit code fits u8")
}

#[must_use = "exit code"]
pub fn clean_bash(args: Vec<OsString>) -> ExitCode {
    match CleanArgs::try_parse_from(args) {
        Ok(parsed) => shell::run(parsed.config(), parsed.script(), parsed.cwd_file()),
        Err(err) => rejected(&err),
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

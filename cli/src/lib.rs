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

use crate::args::{Action, Args};
use crate::guard::{Invocation, Streams};

#[expect(clippy::expect_used, reason = "clap exit codes are 0 or 2")]
fn clap_code(err: &Error) -> u8 {
    u8::try_from(err.exit_code()).expect("clap exit code fits u8")
}

pub(crate) fn emit(code: u8, written: &io::Result<()>) -> ExitCode {
    ExitCode::from(code.max(u8::from(written.is_err())))
}

fn execute(args: Args, program: &str, streams: Streams<'_>) -> ExitCode {
    let (config, action) = args.into_parts();
    match action {
        Action::Guard { protocol } => guard::guard(
            protocol.client(),
            Invocation::new(program, config.as_deref()),
            streams,
        ),
        Action::Install { dir } => install::install(dir.as_deref(), streams.into_stdout()),
        Action::Run { command, cwd_file } => {
            shell::run(config.as_deref(), &command, cwd_file.as_deref())
        }
    }
}

pub fn run(args: Vec<OsString>, stdin: &mut dyn Read, stdout: &mut dyn Write) -> ExitCode {
    let program = args
        .first()
        .map_or_else(String::new, |arg| arg.to_string_lossy().into_owned());
    match Args::try_parse_from(args) {
        Ok(parsed) => execute(parsed, &program, Streams::new(stdin, stdout)),
        Err(err) => emit(clap_code(&err), &err.print()),
    }
}

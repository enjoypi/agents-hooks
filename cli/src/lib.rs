mod args;
mod config;
mod log;

use std::ffi::OsString;
use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::{Error, Parser as _};
use tracing::dispatcher::with_default;

use crate::args::Args;

const CONFIG_ERROR: u8 = 2;

#[expect(clippy::expect_used, reason = "clap exit codes are 0 or 2")]
fn clap_code(err: &Error) -> u8 {
    u8::try_from(err.exit_code()).expect("clap exit code fits u8")
}

fn emit(code: u8, written: &io::Result<()>) -> ExitCode {
    ExitCode::from(code.max(u8::from(written.is_err())))
}

fn execute(args: &Args) -> ExitCode {
    match config::load(args.config()) {
        Ok(settings) => {
            with_default(settings.log(), || tracing::info!("ready"));
            ExitCode::SUCCESS
        }
        Err(err) => fail(&err),
    }
}

fn fail(err: &str) -> ExitCode {
    emit(CONFIG_ERROR, &writeln!(io::stderr().lock(), "{err}"))
}

pub fn run(args: Vec<OsString>) -> ExitCode {
    match Args::try_parse_from(args) {
        Ok(parsed) => execute(&parsed),
        Err(err) => emit(clap_code(&err), &err.print()),
    }
}

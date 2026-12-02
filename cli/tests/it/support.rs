use std::ffi::OsString;
use std::fs;
use std::io;
use std::process::{Command, ExitCode, Output};

use cli::run as run_cli;

pub(crate) const YAML: &str = "log_level: debug\n";

pub(crate) fn binary(args: &[&str]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_cli")).args(args).output()
}

pub(crate) fn config(name: &str, body: &str) -> io::Result<String> {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, body)?;
    Ok(path)
}

pub(crate) fn run(args: &[&str]) -> ExitCode {
    run_cli(args.iter().map(OsString::from).collect())
}

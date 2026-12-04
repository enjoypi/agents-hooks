use core::error::Error;
use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::process::{Child, Command, ExitCode, Output, Stdio};
use std::thread;

use cli::{clean_bash, guard_bash};
use serde_json::{Value, from_str, json};

pub(crate) const SHIPPED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config.yaml");

pub(crate) const SHIPPED_YAML: &str = include_str!("../../config.yaml");

pub(crate) struct Broken;

impl Read for Broken {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("broken"))
    }
}

impl Write for Broken {
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("broken"))
    }

    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("broken"))
    }
}

pub(crate) type Outcome<T> = Result<T, Box<dyn Error>>;

fn argv(program: &str, args: &[&str]) -> Vec<OsString> {
    let mut full = vec![OsString::from(program)];
    full.extend(args.iter().map(OsString::from));
    full
}

pub(crate) fn bash(command: &str) -> String {
    json!({"tool_name": "Bash", "tool_input": {"command": command}}).to_string()
}

pub(crate) fn binary(args: &[&str], stdin: &str, envs: &[(&str, &str)]) -> Outcome<Output> {
    spawn(
        Command::new(env!("CARGO_BIN_EXE_guard-bash"))
            .args(args)
            .envs(envs.iter().copied()),
        stdin,
    )
}

pub(crate) fn clean(args: &[&str], stdin: &str) -> Outcome<Output> {
    clean_with(&xdg("clean-shipped", SHIPPED_YAML)?, args, stdin)
}

pub(crate) fn clean_code(args: &[&str]) -> ExitCode {
    clean_bash(argv("clean-bash", args))
}

pub(crate) fn clean_with(xdg: &str, args: &[&str], stdin: &str) -> Outcome<Output> {
    let mut child = piped(
        Command::new(env!("CARGO_BIN_EXE_clean-bash"))
            .args(args)
            .env("XDG_CONFIG_HOME", xdg),
    )?;
    let written = child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(stdin.as_bytes());
    match written {
        Err(err) if err.kind() != ErrorKind::BrokenPipe => Err(err.into()),
        _ => Ok(child.wait_with_output()?),
    }
}

pub(crate) fn config(name: &str, body: &str) -> Outcome<String> {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, body)?;
    Ok(path)
}

pub(crate) fn guard(args: &[&str], stdin: &str) -> Outcome<(ExitCode, String)> {
    let mut input = stdin.as_bytes();
    let mut output = Vec::new();
    let code = run(args, &mut input, &mut output);
    Ok((code, String::from_utf8(output)?))
}

pub(crate) fn json(text: &str) -> Outcome<Value> {
    Ok(from_str(text)?)
}

fn piped(command: &mut Command) -> io::Result<Child> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

pub(crate) fn run(args: &[&str], stdin: &mut dyn Read, stdout: &mut dyn Write) -> ExitCode {
    guard_bash(argv("guard-bash", args), stdin, stdout)
}

pub(crate) fn shipped_guard(protocol: &str, stdin: &str) -> Outcome<(ExitCode, String)> {
    guard(&["--config", SHIPPED, protocol], stdin)
}

pub(crate) fn spawn(command: &mut Command, stdin: &str) -> Outcome<Output> {
    let mut child = piped(command)?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(stdin.as_bytes())?;
    Ok(child.wait_with_output()?)
}

pub(crate) fn xdg(name: &str, yaml: &str) -> Outcome<String> {
    let root = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    let dir = format!("{root}/agents-hooks");
    fs::create_dir_all(&dir)?;
    let staging = format!("{dir}/{:?}.tmp", thread::current().id());
    fs::write(&staging, yaml)?;
    fs::rename(&staging, format!("{dir}/config.yaml"))?;
    Ok(root)
}

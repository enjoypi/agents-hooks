use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;

use hook::client::claude;
use hook::policy::{Context, decide};
use hook::wrap::{Runner, inner_script, quote};
use serde_json::{Value, json};

use crate::support::{Outcome, parsed};

fn bash(script: &str, dir: &str) -> Outcome<Option<i32>> {
    let status = Command::new("bash")
        .args(["--noprofile", "--norc", "-c", script])
        .current_dir(dir)
        .env("PWD", dir)
        .status()?;
    Ok(status.code())
}

#[test]
fn inner_script_ignores_unwritable_cwd_file() {
    let (zero, three): (i32, i32) = (0, 3);
    for (command, code) in [
        ("set -e; cd /; true", zero),
        ("set -e; cd /; exit 3", three),
    ] {
        let out = Command::new("bash")
            .args([
                "--noprofile",
                "--norc",
                "-c",
                &inner_script(command, Some("/nonexistent/cwd")),
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{command}");
        assert_eq!(String::from_utf8(out.stderr).unwrap(), "", "{command}");
    }
}

#[test]
fn inner_script_without_cwd_file_is_command() {
    assert_eq!(inner_script("ls", None), "ls", "plain");
}

#[test]
fn inner_script_writes_logical_cwd_only_when_changed() {
    let dir = tmp("inner").unwrap();
    let real = format!("{dir}/real");
    let link = format!("{dir}/link");
    fs::create_dir_all(&real).unwrap();
    symlink(&real, &link).unwrap();
    let file = format!("{dir}/cwd");
    let (three, four): (i32, i32) = (3, 4);
    let moved = inner_script(&format!("cd {link}\nexit 3"), Some(&file));
    assert_eq!(bash(&moved, &dir).unwrap(), Some(three), "exit code kept");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        format!("builtin cd ${{ZSH_VERSION:+-q}} -- {link}\n"),
        "logical cwd"
    );
    fs::remove_file(&file).unwrap();
    let stayed = inner_script("cd .; exit 4", Some(&file));
    assert_eq!(bash(&stayed, &dir).unwrap(), Some(four), "exit code kept");
    assert!(fs::metadata(&file).is_err(), "unchanged cwd writes nothing");
}

#[test]
fn outer_ignores_symlinked_cwd_file() {
    let dir = tmp("symlink").unwrap();
    let file = format!("{dir}/cwd");
    fs::write(format!("{dir}/evil"), "echo evil\n").unwrap();
    symlink(format!("{dir}/evil"), &file).unwrap();
    let protocol = claude();
    let call = protocol
        .parse(json!({"tool_name": "Bash", "tool_input": {"command": "x"}}))
        .unwrap();
    let runner = Runner::new("true", file);
    let text = decide(call, Context::new(protocol, &[], &runner))
        .unwrap()
        .unwrap();
    let output = parsed(&text).unwrap();
    let script = output
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(Value::as_str)
        .unwrap();
    let out = Command::new("bash").args(["-c", script]).output().unwrap();
    assert!(out.status.success(), "exit code");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "", "not sourced");
}

#[test]
fn quote_round_trips_through_shell() {
    let value = "a'b\"c$d`e";
    let out = Command::new("bash")
        .args(["-c", &format!("printf %s {}", quote(value))])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), value, "round trip");
}

fn tmp(name: &str) -> Outcome<String> {
    let dir = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    drop(fs::remove_dir_all(&dir));
    fs::create_dir_all(&dir)?;
    Ok(fs::canonicalize(&dir)?.display().to_string())
}

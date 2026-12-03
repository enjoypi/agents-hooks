use std::fs;
use std::process::{Command, ExitCode};

use crate::support::{Outcome, SHIPPED, SHIPPED_YAML, bash, binary, config, json, run};

type Finished = (Option<i32>, String);

#[test]
fn clean_env_and_exit_code() {
    let out = binary(
        &[
            "--config",
            SHIPPED,
            "run",
            "printf %s \"$LANG|${SECRET-unset}|$HOME\"; exit 7",
        ],
        "",
        &[("SECRET", "x"), ("LANG", "en_US.UTF-8"), ("HOME", "/h")],
    )
    .unwrap();
    let seven: i32 = 7;
    assert_eq!(out.status.code(), Some(seven), "exit code");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "C.UTF-8|unset|/h",
        "env"
    );
}

fn exit_code(args: &[&str]) -> ExitCode {
    run(args, &mut &b""[..], &mut Vec::new())
}

#[test]
fn failures_exit_one() {
    let one = ExitCode::from(1);
    let code: i32 = 1;
    let yaml = SHIPPED_YAML.replace("program: bash", "program: /nonexistent/bash");
    let missing = config("no-shell.yaml", &yaml).unwrap();
    let absent = exit_code(&["--config", "/nonexistent/config.yaml", "run", "ls"]);
    assert_eq!(absent, one, "config");
    assert_eq!(exit_code(&["--config", SHIPPED, "run", " "]), one, "empty");
    let exec = binary(&["--config", &missing, "run", "-n"], "", &[]).unwrap();
    assert_eq!(exec.status.code(), Some(code), "exec");
}

fn outer(shell: &str, dir: &str, command: &str) -> Outcome<Finished> {
    let out = binary(
        &["--config", SHIPPED, "guard", "claude"],
        &bash(command),
        &[],
    )?;
    let rewritten = json(&String::from_utf8(out.stdout)?)?
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(|item| item.as_str())
        .ok_or("no command")?
        .to_owned();
    let done = Command::new(shell)
        .args(["-c", &format!("{rewritten}\nrc=$?\npwd\nexit $rc")])
        .current_dir(dir)
        .env("PWD", dir)
        .output()?;
    Ok((done.status.code(), String::from_utf8(done.stdout)?))
}

#[test]
fn outer_shells_follow_cd() {
    let base = format!("{}/outer", env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(format!("{base}/sub")).unwrap();
    let dir = fs::canonicalize(&base).unwrap().display().to_string();
    let (zero, three): (i32, i32) = (0, 3);
    for shell in ["bash", "zsh"] {
        let moved = outer(shell, &dir, "cd sub; exit 3").unwrap();
        assert_eq!(moved, (Some(three), format!("{dir}/sub\n")), "{shell} cd");
        let stayed = outer(shell, &dir, "true").unwrap();
        assert_eq!(stayed, (Some(zero), format!("{dir}\n")), "{shell} stay");
    }
}

#[test]
fn stdin_is_null_and_redirects_work() {
    let dir = format!("{}/stdin", env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(format!("{dir}/f"), "x").unwrap();
    let redirect = format!("cat < {dir}/f");
    let cases = [
        ("echo a | tr a b", "b\n"),
        (redirect.as_str(), "x"),
        ("cat <<E\nhd\nE", "hd\n"),
        ("cat <<< hs", "hs\n"),
        ("cat <(echo ps)", "ps\n"),
        ("cat; read v; echo rc=$?", "rc=1\n"),
    ];
    for (command, expected) in cases {
        assert_eq!(stdout(command).unwrap(), expected, "{command}");
    }
}

fn stdout(command: &str) -> Outcome<String> {
    let out = binary(&["--config", SHIPPED, "run", command], "leak", &[])?;
    Ok(String::from_utf8(out.stdout)?)
}

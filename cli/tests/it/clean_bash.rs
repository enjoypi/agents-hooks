use std::fs;
use std::process::Command;

use crate::support::{
    Outcome, SHIPPED, SHIPPED_YAML, bash, binary, clean, clean_with, json, spawn, xdg,
};

type Finished = (Option<i32>, String);

#[test]
fn clean_env_and_exit_code() {
    let out = spawn(
        Command::new(env!("CARGO_BIN_EXE_clean-bash"))
            .arg("printf %s \"$LANG|${SECRET-unset}|$HOME\"; exit 7")
            .envs([("SECRET", "x"), ("LANG", "en_US.UTF-8"), ("HOME", "/h")])
            .env(
                "XDG_CONFIG_HOME",
                xdg("clean-shipped", SHIPPED_YAML).unwrap(),
            ),
        "",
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

#[test]
fn failures_exit_one() {
    let code_one: i32 = 1;
    let one = Some(code_one);
    let yaml = SHIPPED_YAML.replace("program: bash", "program: /nonexistent/bash");
    let no_shell = xdg("clean-no-shell", &yaml).unwrap();
    let broken = xdg("clean-broken", "oops").unwrap();
    let absent = format!("{}/clean-absent", env!("CARGO_TARGET_TMPDIR"));
    let zero: i32 = 0;
    let code = |dir: &str| clean_with(dir, &["ls"], "").unwrap().status.code();
    assert_eq!(code(&absent), Some(zero), "embedded config");
    assert_eq!(code(&broken), one, "config");
    assert_eq!(code(&no_shell), one, "exec");
    assert_eq!(clean(&[" "], "").unwrap().status.code(), one, "empty");
}

#[test]
fn hyphen_command_runs_in_bash() {
    let out = clean(&["--version"], "").unwrap();
    let missing: i32 = 127;
    assert_eq!(out.status.code(), Some(missing), "not a flag");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "", "no version");
}

#[test]
fn keeps_user_identity() {
    let out = spawn(
        Command::new(env!("CARGO_BIN_EXE_clean-bash"))
            .arg("printf %s \"$USER|$LOGNAME|$SSH_AUTH_SOCK\"")
            .envs([
                ("USER", "u"),
                ("LOGNAME", "l"),
                ("SSH_AUTH_SOCK", "/s"),
                ("CLEAN_BASH_VERSION", "1"),
            ])
            .env(
                "XDG_CONFIG_HOME",
                xdg("clean-shipped", SHIPPED_YAML).unwrap(),
            ),
        "",
    )
    .unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "u|l|/s", "identity");
}

fn outer(shell: &str, dir: &str, command: &str) -> Outcome<Finished> {
    let out = binary(&["--config", SHIPPED, "claude"], &bash(command), &[])?;
    let rewritten = json(&String::from_utf8(out.stdout)?)?
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(|item| item.as_str())
        .ok_or("no command")?
        .to_owned();
    let done = Command::new(shell)
        .args([
            "-c",
            &format!("{rewritten}\nrc=$?\npwd\ntype __ce >/dev/null 2>&1 && echo left\nexit $rc"),
        ])
        .current_dir(dir)
        .env("PWD", dir)
        .env("XDG_CONFIG_HOME", xdg("clean-shipped", SHIPPED_YAML)?)
        .output()?;
    Ok((done.status.code(), String::from_utf8(done.stdout)?))
}

#[test]
fn outer_shells_follow_cd() {
    let base = format!("{}/outer", env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(format!("{base}/a b'c")).unwrap();
    let dir = fs::canonicalize(&base).unwrap().display().to_string();
    let (zero, three): (i32, i32) = (0, 3);
    for shell in ["bash", "zsh"] {
        let moved = outer(shell, &dir, "cd \"a b'c\"; exit 3").unwrap();
        assert_eq!(moved, (Some(three), format!("{dir}/a b'c\n")), "{shell} cd");
        let stayed = outer(shell, &dir, "true").unwrap();
        assert_eq!(stayed, (Some(zero), format!("{dir}\n")), "{shell} stay");
    }
}

#[test]
fn passes_variables_by_prefix() {
    let out = spawn(
        Command::new(env!("CARGO_BIN_EXE_clean-bash"))
            .arg("printf %s \"$XDG_RUNTIME_DIR|$XDG_X|${XDGX-unset}|${MY_XDG_X-unset}|${HOMEX-unset}\"")
            .envs([
                ("XDG_RUNTIME_DIR", "/r"),
                ("XDG_X", "x"),
                ("XDGX", "leak"),
                ("MY_XDG_X", "leak"),
                ("HOMEX", "leak"),
            ])
            .env(
                "XDG_CONFIG_HOME",
                xdg("clean-shipped", SHIPPED_YAML).unwrap(),
            ),
        "",
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "/r|x|unset|unset|unset",
        "prefix"
    );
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
    let out = clean(&[command], "leak")?;
    Ok(String::from_utf8(out.stdout)?)
}

#[test]
fn version_env_prints_version() {
    let absent = format!("{}/clean-absent", env!("CARGO_TARGET_TMPDIR"));
    let out = spawn(
        Command::new(env!("CARGO_BIN_EXE_clean-bash"))
            .env("CLEAN_BASH_VERSION", "")
            .env("XDG_CONFIG_HOME", absent),
        "",
    )
    .unwrap();
    assert!(out.status.success(), "exit code");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("clean-bash {}\n", env!("CARGO_PKG_VERSION")),
        "version"
    );
}

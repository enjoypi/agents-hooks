use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::process::Command;

use crate::support::{Outcome, SHIPPED_YAML, bash, binary, json, spawn};

type Finished = (Option<i32>, String);

fn fresh(name: &str) -> Outcome<String> {
    let dir = format!("{}/install-{name}", env!("CARGO_TARGET_TMPDIR"));
    if let Ok(meta) = fs::symlink_metadata(&dir) {
        if meta.is_dir() {
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o755))?;
            fs::remove_dir_all(&dir)?;
        } else {
            fs::remove_file(&dir)?;
        }
    }
    Ok(dir)
}

fn install(args: &[&str], envs: &[(&str, &str)]) -> Outcome<Finished> {
    let mut full = vec!["install"];
    full.extend_from_slice(args);
    let out = binary(&full, "", envs)?;
    let text = format!(
        "{}{}",
        String::from_utf8(out.stdout)?,
        String::from_utf8(out.stderr)?
    );
    Ok((out.status.code(), text))
}

#[test]
fn installs_binary_and_keeps_existing_config() {
    let (success, failed): (i32, i32) = (0, 1);
    let root = fresh("ok").unwrap();
    let dir = format!("{root}/bin");
    let xdg = format!("{root}/xdg");
    let envs = [("XDG_CONFIG_HOME", xdg.as_str())];
    let (code, text) = install(&[&dir], &envs).unwrap();
    assert_eq!(code, Some(success), "{text}");
    let config = format!("{xdg}/agents-hooks/config.yaml");
    assert!(
        text.contains(&format!("已安装：{dir}/agents-hooks")),
        "{text}"
    );
    assert!(text.contains(&format!("配置：{config}")), "{text}");
    assert!(
        text.contains("注册命令：agents-hooks guard <claude|codex|antigravity>"),
        "{text}"
    );
    let mode = fs::metadata(format!("{dir}/agents-hooks"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0o111, "executable");
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        SHIPPED_YAML,
        "default config"
    );
    assert_eq!(
        rewritten(&dir, &xdg).unwrap(),
        "command 'agents-hooks' run 'ls'",
        "relative program"
    );
    let quiet = SHIPPED_YAML.replace("log_level: warn", "log_level: off");
    fs::write(&config, &quiet).unwrap();
    assert_eq!(
        install(&[&dir], &envs).unwrap().0,
        Some(success),
        "reinstall"
    );
    assert_eq!(fs::read_to_string(&config).unwrap(), quiet, "config kept");
    fs::write(&config, "oops").unwrap();
    let broken = install(&[&dir], &envs).unwrap();
    assert_eq!(broken.0, Some(failed), "broken config fails self check");
    assert!(broken.1.contains("config.yaml"), "{}", broken.1);
}

#[test]
fn installs_to_xdg_by_default() {
    let zero: i32 = 0;
    let home = fresh("home").unwrap();
    let envs = [("HOME", home.as_str()), ("XDG_CONFIG_HOME", "")];
    let (code, text) = install(&[], &envs).unwrap();
    assert_eq!(code, Some(zero), "{text}");
    assert!(
        fs::metadata(format!("{home}/.local/bin/agents-hooks")).is_ok(),
        "bin"
    );
    assert!(
        fs::metadata(format!("{home}/.config/agents-hooks/config.yaml")).is_ok(),
        "config"
    );
}

#[test]
fn reports_each_failure() {
    let one: i32 = 1;
    let failed = Some(one);
    let root = fresh("fail").unwrap();
    fs::create_dir_all(&root).unwrap();
    let xdg = format!("{root}/xdg");
    let envs = [("XDG_CONFIG_HOME", xdg.as_str())];
    let file = format!("{root}/file");
    fs::write(&file, "x").unwrap();
    let under = format!("{file}/sub");
    assert_eq!(
        install(&[&under], &envs).unwrap().0,
        failed,
        "dir under a file"
    );

    let locked = format!("{root}/locked");
    fs::create_dir_all(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let copy = install(&[&locked], &envs).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(copy.0, failed, "read-only dir: {}", copy.1);

    let busy = format!("{root}/busy");
    fs::create_dir_all(format!("{busy}/agents-hooks/x")).unwrap();
    assert_eq!(
        install(&[&busy], &envs).unwrap().0,
        failed,
        "target is a directory"
    );

    let bin = format!("{root}/bin");
    let homeless = [("HOME", ""), ("XDG_CONFIG_HOME", "")];
    assert_eq!(install(&[], &homeless).unwrap().0, failed, "no bin dir");
    assert_eq!(
        install(&[&bin], &homeless).unwrap().0,
        failed,
        "no config dir"
    );
    let blocked = [("XDG_CONFIG_HOME", file.as_str())];
    assert_eq!(
        install(&[&bin], &blocked).unwrap().0,
        failed,
        "config dir blocked"
    );

    let dangling = format!("{root}/dangling");
    fs::create_dir_all(format!("{dangling}/agents-hooks")).unwrap();
    symlink(
        "/nonexistent/dir/x.yaml",
        format!("{dangling}/agents-hooks/config.yaml"),
    )
    .unwrap();
    let unwritable = [("XDG_CONFIG_HOME", dangling.as_str())];
    assert_eq!(
        install(&[&bin], &unwritable).unwrap().0,
        failed,
        "config not writable"
    );
}

fn rewritten(dir: &str, xdg: &str) -> Outcome<String> {
    let out = spawn(
        Command::new("agents-hooks")
            .args(["guard", "codex"])
            .env("PATH", dir)
            .env("XDG_CONFIG_HOME", xdg),
        &bash("ls"),
    )?;
    let value = json(&String::from_utf8(out.stdout)?)?;
    let command = value
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(|item| item.as_str())
        .ok_or("no command")?;
    Ok(command.to_owned())
}

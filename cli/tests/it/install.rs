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
        text.contains(&format!("已安装：{dir}/guard-bash、{dir}/clean-bash")),
        "{text}"
    );
    assert!(text.contains(&format!("配置：{config}")), "{text}");
    assert!(
        text.contains("注册命令：guard-bash <claude|codex|antigravity>"),
        "{text}"
    );
    for name in ["guard-bash", "clean-bash"] {
        let mode = fs::metadata(format!("{dir}/{name}"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "{name} executable");
    }
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        SHIPPED_YAML,
        "default config"
    );
    assert_eq!(
        rewritten(&dir, &xdg).unwrap(),
        "command 'clean-bash' 'ls'",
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
        fs::metadata(format!("{home}/.local/bin/clean-bash")).is_ok(),
        "bin"
    );
    assert!(
        fs::metadata(format!("{home}/.config/agents-hooks/config.yaml")).is_ok(),
        "config"
    );
}

#[test]
fn keeps_dangling_config_link() {
    let one: i32 = 1;
    let root = fresh("dangling").unwrap();
    let settings = format!("{root}/xdg/agents-hooks");
    fs::create_dir_all(&settings).unwrap();
    let link = format!("{settings}/config.yaml");
    symlink("/nonexistent/dir/x.yaml", &link).unwrap();
    let xdg = format!("{root}/xdg");
    let done = install(&[&format!("{root}/bin")], &[("XDG_CONFIG_HOME", &xdg)]).unwrap();
    assert_eq!(done.0, Some(one), "{}", done.1);
    assert!(
        fs::symlink_metadata(&link).unwrap().is_symlink(),
        "link kept"
    );
}

#[test]
fn missing_clean_bash_fails() {
    let one: i32 = 1;
    let root = fresh("alone").unwrap();
    let lone = format!("{root}/lone");
    fs::create_dir_all(&lone).unwrap();
    let exe = format!("{lone}/guard-bash");
    let copied = fs::copy(env!("CARGO_BIN_EXE_guard-bash"), &exe).unwrap();
    assert!(copied > 0, "copied");
    let xdg = format!("{root}/xdg");
    let out = spawn(
        Command::new(&exe)
            .args(["install", &format!("{root}/bin")])
            .env("XDG_CONFIG_HOME", &xdg),
        "",
    )
    .unwrap();
    assert_eq!(out.status.code(), Some(one), "no clean-bash");
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("clean-bash"),
        "names missing file"
    );
}

#[test]
fn read_only_config_dir_fails() {
    let one: i32 = 1;
    let root = fresh("config-locked").unwrap();
    let xdg = format!("{root}/xdg");
    let settings = format!("{xdg}/agents-hooks");
    fs::create_dir_all(&settings).unwrap();
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o555)).unwrap();
    let done = install(&[&format!("{root}/bin")], &[("XDG_CONFIG_HOME", &xdg)]).unwrap();
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(done.0, Some(one), "{}", done.1);
    assert!(done.1.contains("config.yaml"), "{}", done.1);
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

    for name in ["clean-bash", "guard-bash"] {
        let busy = format!("{root}/busy-{name}");
        fs::create_dir_all(format!("{busy}/{name}/x")).unwrap();
        assert_eq!(
            install(&[&busy], &envs).unwrap().0,
            failed,
            "{name} is a directory"
        );
    }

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
}

fn rewritten(dir: &str, xdg: &str) -> Outcome<String> {
    let out = spawn(
        Command::new("guard-bash")
            .args(["codex"])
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

#[test]
fn unusable_shell_fails_self_check() {
    let one: i32 = 1;
    let root = fresh("no-shell").unwrap();
    let xdg = format!("{root}/xdg");
    let settings = format!("{xdg}/agents-hooks");
    fs::create_dir_all(&settings).unwrap();
    let yaml = SHIPPED_YAML.replace("program: bash", "program: /nonexistent/bash");
    fs::write(format!("{settings}/config.yaml"), yaml).unwrap();
    let done = install(&[&format!("{root}/bin")], &[("XDG_CONFIG_HOME", &xdg)]).unwrap();
    assert_eq!(done.0, Some(one), "{}", done.1);
    assert!(done.1.contains("自检未通过"), "{}", done.1);
}

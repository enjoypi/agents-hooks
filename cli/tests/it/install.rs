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

fn install(dir: &str) -> Outcome<Finished> {
    let out = binary(&["install", dir], "", &[])?;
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
    let dir = fresh("ok").unwrap();
    let (code, text) = install(&dir).unwrap();
    assert_eq!(code, Some(success), "{text}");
    assert!(
        text.contains(&format!(
            "{dir}/agents-hooks guard <claude|codex|antigravity>"
        )),
        "{text}"
    );
    let mode = fs::metadata(format!("{dir}/agents-hooks"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0o111, "executable");
    let config = format!("{dir}/agents-hooks.yaml");
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        SHIPPED_YAML,
        "default config"
    );
    let guarded = spawn(
        Command::new(format!("{dir}/agents-hooks")).args(["guard", "codex"]),
        &bash("ls"),
    )
    .unwrap();
    let command = json(&String::from_utf8(guarded.stdout).unwrap())
        .unwrap()
        .pointer("/hookSpecificOutput/updatedInput/command")
        .and_then(|item| item.as_str().map(str::to_owned))
        .unwrap_or_default();
    assert_eq!(
        command,
        format!("command '{dir}/agents-hooks' run 'ls'"),
        "default config not forwarded"
    );
    let quiet = SHIPPED_YAML.replace("log_level: warn", "log_level: off");
    fs::write(&config, &quiet).unwrap();
    assert_eq!(install(&dir).unwrap().0, Some(success), "reinstall");
    assert_eq!(fs::read_to_string(&config).unwrap(), quiet, "config kept");
    fs::write(&config, "oops").unwrap();
    let broken = install(&dir).unwrap();
    assert_eq!(broken.0, Some(failed), "broken config fails self check");
    assert!(broken.1.contains("agents-hooks.yaml"), "{}", broken.1);
}

#[test]
fn reports_each_failure() {
    let one: i32 = 1;
    let failed = Some(one);
    let file = fresh("file").unwrap();
    fs::write(&file, "x").unwrap();
    assert_eq!(
        install(&format!("{file}/sub")).unwrap().0,
        failed,
        "dir under a file"
    );

    let locked = fresh("locked").unwrap();
    fs::create_dir_all(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let copy = install(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(copy.0, failed, "read-only dir: {}", copy.1);

    let busy = fresh("busy").unwrap();
    fs::create_dir_all(format!("{busy}/agents-hooks/x")).unwrap();
    assert_eq!(install(&busy).unwrap().0, failed, "target is a directory");

    let dangling = fresh("dangling").unwrap();
    fs::create_dir_all(&dangling).unwrap();
    symlink(
        "/nonexistent/dir/x.yaml",
        format!("{dangling}/agents-hooks.yaml"),
    )
    .unwrap();
    assert_eq!(install(&dangling).unwrap().0, failed, "config not writable");
}

use std::process::ExitCode;

use std::fs;

use crate::support::{Outcome, SHIPPED_YAML, bash, binary, config, guard};

#[test]
fn bad_pattern_denies() {
    let yaml = format!("{SHIPPED_YAML}  - pattern: '('\n    reason: bad\n");
    let path = config("bad-pattern.yaml", &yaml).unwrap();
    assert!(
        denied(&["--config", &path, "claude"], "regex").unwrap(),
        "regex"
    );
}

#[test]
fn default_config_follows_xdg() {
    let home = format!("{}/xdg-home", env!("CARGO_TARGET_TMPDIR"));
    let path = format!("{home}/.config/agents-hooks/config.yaml");
    fs::create_dir_all(format!("{home}/.config/agents-hooks")).unwrap();
    fs::write(&path, "oops").unwrap();
    let relative = [("HOME", home.as_str()), ("XDG_CONFIG_HOME", "rel")];
    for (envs, needle) in [
        (&relative[..], path.as_str()),
        (&[("HOME", ""), ("XDG_CONFIG_HOME", "")][..], "HOME"),
    ] {
        let out = binary(&["claude"], &bash("ls"), envs).unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success(), "{needle}");
        assert!(text.contains("\"permissionDecision\":\"deny\""), "{text}");
        assert!(text.contains(needle), "{text}");
    }
}

#[test]
fn default_config_is_embedded() {
    let absent = format!("{}/config-absent", env!("CARGO_TARGET_TMPDIR"));
    let envs = [("XDG_CONFIG_HOME", absent.as_str())];
    for (command, decision) in [("ls", "allow"), ("npx x", "deny")] {
        let out = binary(&["claude"], &bash(command), &envs).unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            text.contains(&format!("\"permissionDecision\":\"{decision}\"")),
            "{text}"
        );
    }
}

fn denied(args: &[&str], needle: &str) -> Outcome<bool> {
    let (code, out) = guard(args, &bash("ls"))?;
    let deny = out.contains("\"permissionDecision\":\"deny\"");
    Ok(code == ExitCode::SUCCESS && deny && out.contains(needle))
}

#[test]
fn errors_hide_config_values() {
    let secret = "ghp_example";
    let forced = format!("    GH_TOKEN: {secret}\ndenny:");
    for (name, yaml) in [
        ("leak-line.yaml", SHIPPED_YAML.replace("deny:", &forced)),
        (
            "leak-type.yaml",
            SHIPPED_YAML.replace("error_code: 1", &format!("error_code: {secret}")),
        ),
        (
            "leak-map.yaml",
            SHIPPED_YAML.replace(
                "  forced:\n    LC_ALL: C.UTF-8\n    LANG: C.UTF-8\n",
                &format!("  forced: {secret}\n"),
            ),
        ),
        (
            "leak-level.yaml",
            SHIPPED_YAML.replace("log_level: warn", &format!("log_level: {secret}")),
        ),
    ] {
        assert!(yaml.contains(secret), "{name}");
        let path = config(name, &yaml).unwrap();
        let out = guard(&["--config", &path, "claude"], &bash("ls"))
            .unwrap()
            .1;
        assert!(out.contains("\"permissionDecision\":\"deny\""), "{out}");
        assert!(!out.contains(secret), "{out}");
    }
}

#[test]
fn invalid_config_denies() {
    for (name, yaml) in [
        ("unknown-field.yaml", format!("{SHIPPED_YAML}extra: 1\n")),
        (
            "bad-yaml.yaml",
            SHIPPED_YAML.replace("log_level: warn", "log_level: [warn"),
        ),
        (
            "bad-level.yaml",
            SHIPPED_YAML.replace("log_level: warn", "log_level: loud"),
        ),
    ] {
        let path = config(name, &yaml).unwrap();
        assert!(
            denied(&["--config", &path, "claude"], name).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn unreadable_config_denies() {
    let dir = env!("CARGO_TARGET_TMPDIR");
    for path in ["/nonexistent/config.yaml", dir] {
        assert!(
            denied(&["--config", path, "claude"], path).unwrap(),
            "{path}"
        );
    }
}

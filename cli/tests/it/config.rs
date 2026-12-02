use std::process::ExitCode;

use crate::support::{Outcome, SHIPPED_YAML, bash, config, guard};

#[test]
fn bad_pattern_denies() {
    let yaml = format!("{SHIPPED_YAML}  - pattern: '('\n    reason: bad\n");
    let path = config("bad-pattern.yaml", &yaml).unwrap();
    assert!(
        denied(&["--config", &path, "guard", "claude"], "regex").unwrap(),
        "regex"
    );
}

fn denied(args: &[&str], needle: &str) -> Outcome<bool> {
    let (code, out) = guard(args, &bash("ls"))?;
    let deny = out.contains("\"permissionDecision\":\"deny\"");
    Ok(code == ExitCode::SUCCESS && deny && out.contains(needle))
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
            denied(&["--config", &path, "guard", "claude"], name).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn unreadable_config_denies() {
    let dir = env!("CARGO_TARGET_TMPDIR");
    for path in ["/nonexistent/config.yaml", dir] {
        assert!(
            denied(&["--config", path, "guard", "claude"], path).unwrap(),
            "{path}"
        );
    }
    assert!(
        denied(&["guard", "claude"], ".yaml").unwrap(),
        "default path"
    );
}

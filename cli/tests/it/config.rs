use std::process::ExitCode;

use crate::support::{YAML, binary, config, run};

const SHIPPED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/config.yaml");

#[test]
fn invalid_config_fails() {
    for (name, yaml) in [
        ("unknown-field.yaml", format!("{YAML}extra: 1\n")),
        ("bad-yaml.yaml", YAML.replace("debug", "[debug")),
        ("bad-level.yaml", YAML.replace("debug", "loud")),
    ] {
        let path = config(name, &yaml).unwrap();
        assert_eq!(
            run(&["cli", "--config", path.as_str()]),
            ExitCode::from(2),
            "{name}"
        );
    }
    assert_eq!(
        run(&["cli", "--config", "/nonexistent/config.yaml"]),
        ExitCode::from(2)
    );
}

#[test]
fn off_level_logs_nothing() {
    let path = config("off.yaml", &YAML.replace("debug", "off")).unwrap();
    let out = binary(&["--config", path.as_str()]).unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "");
}

#[test]
fn shipped_config_logs_ready() {
    let out = binary(&["--config", SHIPPED]).unwrap();
    assert!(out.status.success());
    let log = String::from_utf8(out.stderr).unwrap();
    assert!(log.contains(r#""level":"INFO""#));
    assert!(log.contains(r#""message":"ready""#));
}

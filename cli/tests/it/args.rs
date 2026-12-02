use std::process::ExitCode;

use cli::run as run_cli;

use crate::support::{binary, guard};

#[test]
fn help_and_bad_args_follow_clap_codes() {
    let bad = ExitCode::from(2);
    assert_eq!(guard(&["--help"], "").unwrap().0, ExitCode::SUCCESS, "help");
    for args in [&["--bogus"][..], &["guard"], &["guard", "bogus"], &["run"]] {
        assert_eq!(guard(args, "").unwrap().0, bad, "{args:?}");
    }
    let empty = run_cli(Vec::new(), &mut &b""[..], &mut Vec::new());
    assert_eq!(empty, bad, "no argv0");
}

#[test]
fn version_prints_package_version() {
    for flag in ["--version", "-V"] {
        let out = binary(&[flag], "", &[]).unwrap();
        assert!(out.status.success(), "{flag}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("agents-hooks {}\n", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
    }
}

use std::process::ExitCode;

use cli::{clean_bash, guard_bash};

use crate::support::{binary, clean, clean_code, guard};

#[test]
fn help_and_bad_args_follow_clap_codes() {
    let bad = ExitCode::from(2);
    assert_eq!(guard(&["--help"], "").unwrap().0, ExitCode::SUCCESS, "help");
    for args in [&["--bogus"][..], &[], &["bogus"], &["run", "ls"]] {
        assert_eq!(guard(args, "").unwrap().0, bad, "guard {args:?}");
    }
    for args in [&[][..], &["--config"], &["ls", "f", "extra"]] {
        assert_eq!(clean_code(args), bad, "clean {args:?}");
    }
    let empty = guard_bash(Vec::new(), &mut &b""[..], &mut Vec::new());
    assert_eq!(empty, bad, "guard no argv0");
    let none = clean_bash(Vec::new());
    assert_eq!(none, bad, "clean no argv0");
}

#[test]
fn version_prints_package_version() {
    let version = env!("CARGO_PKG_VERSION");
    for flag in ["--version", "-V"] {
        let out = binary(&[flag], "", &[]).unwrap();
        assert!(out.status.success(), "{flag}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("guard-bash {version}\n"),
            "guard {flag}"
        );
        let other = clean(&[flag], "").unwrap();
        assert_eq!(
            String::from_utf8(other.stdout).unwrap(),
            format!("clean-bash {version}\n"),
            "clean {flag}"
        );
    }
}

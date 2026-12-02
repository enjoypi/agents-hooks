use std::process::ExitCode;

use crate::support::guard;

#[test]
fn help_and_bad_args_follow_clap_codes() {
    let bad = ExitCode::from(2);
    assert_eq!(guard(&["--help"], "").unwrap().0, ExitCode::SUCCESS, "help");
    for args in [&["--bogus"][..], &["guard"], &["guard", "bogus"], &["run"]] {
        assert_eq!(guard(args, "").unwrap().0, bad, "{args:?}");
    }
}

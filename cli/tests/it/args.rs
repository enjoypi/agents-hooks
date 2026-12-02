use std::process::ExitCode;

use crate::support::run;

#[test]
fn help_and_bad_args_follow_clap_codes() {
    assert_eq!(run(&["cli", "--help"]), ExitCode::SUCCESS);
    assert_eq!(run(&["cli", "--bogus"]), ExitCode::from(2));
}

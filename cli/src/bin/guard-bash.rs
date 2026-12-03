use std::env;
use std::io;
use std::process::ExitCode;

use cli::guard_bash;

fn main() -> ExitCode {
    guard_bash(
        env::args_os().collect(),
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )
}

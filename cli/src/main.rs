use std::env;
use std::process::ExitCode;

use cli::run;

fn main() -> ExitCode {
    run(env::args_os().collect())
}

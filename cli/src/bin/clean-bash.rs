use std::env;
use std::process::ExitCode;

use cli::clean_bash;

fn main() -> ExitCode {
    clean_bash(env::args_os().collect())
}

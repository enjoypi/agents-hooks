use std::env;
use std::io;
use std::process::ExitCode;

use cli::run;

fn main() -> ExitCode {
    run(
        env::args_os().collect(),
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )
}

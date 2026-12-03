use std::env;
use std::io::{self, Write as _};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use hook::wrap::inner_script;

use crate::config::{self, Settings};
use crate::emit;

const UNAVAILABLE: u8 = 1;

fn launch(settings: &Settings, command: &str, cwd_file: Option<&str>) -> (u8, String) {
    let code = settings.run_error_code();
    if command.trim().is_empty() {
        return (code, "缺少参数：命令".to_owned());
    }
    let shell = settings.shell();
    let vars = settings.env();
    let err = Command::new(shell.program())
        .args(shell.args())
        .arg(inner_script(command, cwd_file))
        .stdin(Stdio::null())
        .env_clear()
        .envs(vars.forced())
        .envs(
            vars.allow()
                .iter()
                .filter_map(|key| env::var_os(key).map(|value| (key, value))),
        )
        .exec();
    (code, format!("{}: {err}", shell.program()))
}

pub(crate) fn run(config: Option<&Path>, command: &str, cwd_file: Option<&str>) -> ExitCode {
    let (code, message) = config::load(config).map_or_else(
        |err| (UNAVAILABLE, err),
        |settings| launch(&settings, command, cwd_file),
    );
    emit(code, &writeln!(io::stderr().lock(), "{message}"))
}

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hook::client::claude;

use crate::args::exe;
use crate::emit;
use crate::guard::{self, Streams};

const ALLOWED: &str = r#""permissionDecision":"allow""#;

const DEFAULT_CONFIG: &str = include_str!("../config.yaml");

const FAILURE: u8 = 1;

const PROBE: &str = r#"{"tool_name":"Bash","tool_input":{"command":"true"}}"#;

fn describe(path: &Path, err: &io::Error) -> String {
    format!("{}: {err}", path.display())
}

#[expect(
    clippy::expect_used,
    reason = "an executable path always ends with a file name"
)]
fn file_name(path: &Path) -> &Path {
    Path::new(path.file_name().expect("executable file name"))
}

fn healthy(config: &Path) -> bool {
    let mut input = PROBE.as_bytes();
    let mut output = Vec::new();
    let code = guard::guard(
        claude(),
        Some(config),
        Streams::new(&mut input, &mut output),
    );
    let allowed = String::from_utf8_lossy(&output).contains(ALLOWED);
    (code, allowed) == (ExitCode::SUCCESS, true)
}

pub(crate) fn install(dir: &Path, stdout: &mut dyn Write) -> ExitCode {
    match place(dir) {
        Ok(target) => {
            let shown = target.display();
            let written = writeln!(
                stdout,
                "已安装：{shown}\n注册命令：{shown} guard <claude|codex|antigravity>"
            );
            emit(0, &written)
        }
        Err(err) => emit(FAILURE, &writeln!(io::stderr().lock(), "{err}")),
    }
}

fn place(dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|err| describe(dir, &err))?;
    let source = exe();
    let target = dir.join(file_name(&source));
    let staging = target.with_extension("tmp");
    fs::copy(&source, &staging)
        .map(drop)
        .map_err(|err| describe(&staging, &err))?;
    fs::rename(&staging, &target).map_err(|err| describe(&target, &err))?;
    let config = target.with_extension("yaml");
    if !config.exists() {
        fs::write(&config, DEFAULT_CONFIG).map_err(|err| describe(&config, &err))?;
    }
    if !healthy(&config) {
        return Err(format!("{}: 自检未通过", config.display()));
    }
    Ok(target)
}

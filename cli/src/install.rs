use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hook::client::claude;

use crate::emit;
use crate::guard::{self, Invocation, Streams};
use crate::xdg::{NAME, bin_dir, config_dir, config_file};

const ALLOWED: &str = r#""permissionDecision":"allow""#;

const DEFAULT_CONFIG: &str = include_str!("../config.yaml");

const FAILURE: u8 = 1;

const PROBE: &str = r#"{"tool_name":"Bash","tool_input":{"command":"true"}}"#;

struct Placed {
    config: PathBuf,
    target: PathBuf,
}

fn describe(path: &Path, err: &io::Error) -> String {
    format!("{}: {err}", path.display())
}

#[expect(
    clippy::expect_used,
    reason = "the running executable always has a path"
)]
fn exe() -> PathBuf {
    env::current_exe().expect("current executable path")
}

fn healthy() -> bool {
    let mut input = PROBE.as_bytes();
    let mut output = Vec::new();
    let streams = Streams::new(&mut input, &mut output);
    let code = guard::guard(claude(), Invocation::new(NAME, None), streams);
    let allowed = String::from_utf8_lossy(&output).contains(ALLOWED);
    (code, allowed) == (ExitCode::SUCCESS, true)
}

pub(crate) fn install(dir: Option<&Path>, stdout: &mut dyn Write) -> ExitCode {
    match place(dir) {
        Ok(placed) => {
            let written = writeln!(
                stdout,
                "已安装：{}\n配置：{}\n注册命令：{NAME} guard <claude|codex|antigravity>",
                placed.target.display(),
                placed.config.display()
            );
            emit(0, &written)
        }
        Err(err) => emit(FAILURE, &writeln!(io::stderr().lock(), "{err}")),
    }
}

fn place(chosen: Option<&Path>) -> Result<Placed, String> {
    let dir = match chosen {
        Some(path) => path.to_path_buf(),
        None => bin_dir()?,
    };
    let settings = config_dir()?;
    fs::create_dir_all(&dir).map_err(|err| describe(&dir, &err))?;
    let target = dir.join(NAME);
    let staging = target.with_extension("tmp");
    fs::copy(exe(), &staging)
        .map(drop)
        .map_err(|err| describe(&staging, &err))?;
    fs::rename(&staging, &target).map_err(|err| describe(&target, &err))?;
    fs::create_dir_all(&settings).map_err(|err| describe(&settings, &err))?;
    let config = config_file(&settings);
    if !config.exists() {
        fs::write(&config, DEFAULT_CONFIG).map_err(|err| describe(&config, &err))?;
    }
    if !healthy() {
        return Err(format!("{}: 自检未通过", config.display()));
    }
    Ok(Placed { config, target })
}

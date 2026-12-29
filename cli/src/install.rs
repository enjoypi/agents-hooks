use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use hook::client::claude;

use crate::args::{CLEAN, GUARD};
use crate::emit;
use crate::guard::{self, Invocation, Streams};
use crate::xdg::{bin_dir, config_dir, config_file};

const ALLOWED: &str = r#""permissionDecision":"allow""#;

const DEFAULT_CONFIG: &str = include_str!("../config.yaml");

const FAILURE: u8 = 1;

const PROBE: &str = r#"{"tool_name":"Bash","tool_input":{"command":"true"}}"#;

type Fill<'src> = dyn Fn(&Path) -> Result<(), String> + 'src;

struct Placed {
    config: PathBuf,
    dir: PathBuf,
}

fn copy(source: &Path, target: &Path) -> Result<(), String> {
    replace(target, &|staging| {
        fs::copy(source, staging)
            .map(drop)
            .map_err(|err| format!("{} -> {}: {err}", source.display(), staging.display()))
    })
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

fn healthy(clean: &Path) -> bool {
    let mut input = PROBE.as_bytes();
    let mut output = Vec::new();
    let streams = Streams::new(&mut input, &mut output);
    let code = guard::guard(claude(), Invocation::new(GUARD, None), streams);
    let allowed = String::from_utf8_lossy(&output).contains(ALLOWED);
    let ran = Command::new(clean).arg("true").status();
    (code, allowed) == (ExitCode::SUCCESS, true) && ran.is_ok_and(|status| status.success())
}

pub(crate) fn install(dir: Option<&Path>, stdout: &mut dyn Write) -> ExitCode {
    match place(dir) {
        Ok(placed) => {
            let base = placed.dir.display();
            let written = writeln!(
                stdout,
                "已安装：{base}/{GUARD}、{base}/{CLEAN}\n配置：{}\n注册命令：{GUARD} <claude|codex|antigravity>",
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
    let source = exe();
    let clean = dir.join(CLEAN);
    copy(&source.with_file_name(CLEAN), &clean)?;
    copy(&source, &dir.join(GUARD))?;
    fs::create_dir_all(&settings).map_err(|err| describe(&settings, &err))?;
    let config = config_file(&settings);
    if fs::symlink_metadata(&config).is_err() {
        replace(&config, &|staging| {
            fs::write(staging, DEFAULT_CONFIG).map_err(|err| describe(&config, &err))
        })?;
    }
    if !healthy(&clean) {
        return Err(format!("{}: 自检未通过", config.display()));
    }
    Ok(Placed { config, dir })
}

fn replace(target: &Path, fill: &Fill<'_>) -> Result<(), String> {
    let staging = target.with_extension("tmp");
    fill(&staging)?;
    fs::rename(&staging, target).map_err(|err| describe(target, &err))
}

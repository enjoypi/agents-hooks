use alloc::collections::BTreeMap;
use core::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

use hook::deny::Rule;
use serde::Deserialize;
use serde_saphyr::from_str;
use tracing_subscriber::filter::LevelFilter;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Env {
    allow: Vec<String>,
    forced: BTreeMap<String, String>,
}

impl Env {
    pub(crate) fn allow(&self) -> &[String] {
        &self.allow
    }

    pub(crate) const fn forced(&self) -> &BTreeMap<String, String> {
        &self.forced
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    cwd_file_prefix: String,
    deny: Vec<Rule>,
    env: Env,
    log_level: String,
    run_error_code: u8,
    shell: Shell,
}

pub(crate) struct Settings {
    file: File,
    level: LevelFilter,
    path: PathBuf,
}

impl Settings {
    pub(crate) fn cwd_file_prefix(&self) -> &str {
        &self.file.cwd_file_prefix
    }

    pub(crate) fn deny(&self) -> &[Rule] {
        &self.file.deny
    }

    pub(crate) const fn env(&self) -> &Env {
        &self.file.env
    }

    pub(crate) const fn level(&self) -> LevelFilter {
        self.level
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) const fn run_error_code(&self) -> u8 {
        self.file.run_error_code
    }

    pub(crate) const fn shell(&self) -> &Shell {
        &self.file.shell
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Shell {
    args: Vec<String>,
    program: String,
}

impl Shell {
    pub(crate) fn args(&self) -> &[String] {
        &self.args
    }

    pub(crate) fn program(&self) -> &str {
        &self.program
    }
}

fn describe(path: &Path, err: &dyn Display) -> String {
    format!("{}: {err}", path.display())
}

pub(crate) fn load(path: &Path) -> Result<Settings, String> {
    let full = fs::canonicalize(path).map_err(|err| describe(path, &err))?;
    let text = fs::read_to_string(&full).map_err(|err| describe(path, &err))?;
    let file: File = from_str(&text).map_err(|err| describe(path, &err))?;
    let level = file
        .log_level
        .parse::<LevelFilter>()
        .map_err(|err| format!("{}: log_level: {err}", path.display()))?;
    Ok(Settings {
        file,
        level,
        path: full,
    })
}

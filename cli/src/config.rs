use alloc::collections::BTreeMap;
use core::fmt::Display;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use hook::deny::Rule;
use serde::Deserialize;
use serde_saphyr::from_str;
use tracing_subscriber::filter::LevelFilter;

use crate::xdg::config_path;

const EMBEDDED: &str = include_str!("../config.yaml");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Env {
    allow: Vec<String>,
    forced: BTreeMap<String, String>,
}

impl Env {
    pub(crate) fn allows(&self, name: &OsStr) -> bool {
        self.allow.iter().any(|item| {
            item.strip_suffix('*').map_or_else(
                || name == item.as_str(),
                |prefix| name.as_encoded_bytes().starts_with(prefix.as_bytes()),
            )
        })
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
    error_code: u8,
    log_level: String,
    shell: Shell,
}

pub(crate) struct Settings {
    file: File,
    level: LevelFilter,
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

    pub(crate) const fn error_code(&self) -> u8 {
        self.file.error_code
    }

    pub(crate) const fn level(&self) -> LevelFilter {
        self.level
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

pub(crate) fn load(explicit: Option<&Path>) -> Result<Settings, String> {
    let path = config_path(explicit)?;
    let text = match fs::read_to_string(&path) {
        Err(err) if explicit.is_none() && err.kind() == ErrorKind::NotFound => EMBEDDED.to_owned(),
        read => read.map_err(|err| describe(&path, &err))?,
    };
    let file: File = from_str(&text).map_err(|err| describe(&path, err.without_snippet()))?;
    let level = file
        .log_level
        .parse::<LevelFilter>()
        .map_err(|err| format!("{}: log_level: {err}", path.display()))?;
    Ok(Settings { file, level })
}

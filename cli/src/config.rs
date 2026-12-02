use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde_saphyr::from_str;
use tracing::Dispatch;
use tracing_subscriber::filter::LevelFilter;

use crate::log;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    log_level: String,
}

pub(crate) struct Settings {
    log: Dispatch,
}

impl Settings {
    pub(crate) const fn log(&self) -> &Dispatch {
        &self.log
    }
}

pub(crate) fn load(path: &Path) -> Result<Settings, String> {
    let text = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let file: File = from_str(&text).map_err(|err| format!("{}: {err}", path.display()))?;
    let level = file
        .log_level
        .parse::<LevelFilter>()
        .map_err(|err| format!("{}: log_level: {err}", path.display()))?;
    Ok(Settings {
        log: log::dispatch(level),
    })
}

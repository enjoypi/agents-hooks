use std::env;
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "config.yaml";

pub(crate) const NAME: &str = "agents-hooks";

const NO_HOME: &str = "HOME 未设置，无法确定默认路径";

pub(crate) fn bin_dir() -> Result<PathBuf, String> {
    Ok(home()?.join(".local").join("bin"))
}

pub(crate) fn config_dir() -> Result<PathBuf, String> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    let root = match base {
        Some(path) => path,
        None => home()?.join(".config"),
    };
    Ok(root.join(NAME))
}

pub(crate) fn config_file(dir: &Path) -> PathBuf {
    dir.join(CONFIG_FILE)
}

pub(crate) fn config_path(explicit: Option<&Path>) -> Result<PathBuf, String> {
    match explicit {
        Some(path) => Ok(path.to_path_buf()),
        None => Ok(config_file(&config_dir()?)),
    }
}

fn home() -> Result<PathBuf, String> {
    env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| NO_HOME.to_owned())
}

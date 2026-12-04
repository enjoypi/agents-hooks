use std::path::PathBuf;

use clap::{Parser, Subcommand};

pub(crate) const CLEAN: &str = "clean-bash";

pub(crate) const CLEAN_VERSION_ENV: &str = "CLEAN_BASH_VERSION";

pub(crate) const GUARD: &str = "guard-bash";

#[derive(Subcommand)]
pub(crate) enum Action {
    Antigravity,
    Claude,
    Codex,
    Install { dir: Option<PathBuf> },
}

#[derive(Parser)]
#[command(name = GUARD, version)]
pub(crate) struct GuardArgs {
    #[command(subcommand)]
    action: Action,
    #[arg(long)]
    config: Option<PathBuf>,
}

impl GuardArgs {
    pub(crate) fn into_parts(self) -> (Option<PathBuf>, Action) {
        (self.config, self.action)
    }
}

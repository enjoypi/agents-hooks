use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

pub(crate) const CLEAN: &str = "clean-bash";

pub(crate) const GUARD: &str = "guard-bash";

#[derive(Subcommand)]
pub(crate) enum Action {
    Antigravity,
    Claude,
    Codex,
    Install { dir: Option<PathBuf> },
}

#[derive(Parser)]
#[command(name = CLEAN, version)]
pub(crate) struct CleanArgs {
    #[arg(allow_hyphen_values = true)]
    command: String,
    #[arg(long)]
    config: Option<PathBuf>,
    cwd_file: Option<String>,
}

impl CleanArgs {
    pub(crate) fn config(&self) -> Option<&Path> {
        self.config.as_deref()
    }

    pub(crate) fn cwd_file(&self) -> Option<&str> {
        self.cwd_file.as_deref()
    }

    pub(crate) fn script(&self) -> &str {
        &self.command
    }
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

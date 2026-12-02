use std::env;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use hook::client::{Protocol, antigravity, claude, codex};

#[derive(Subcommand)]
pub(crate) enum Action {
    Guard {
        protocol: Name,
    },
    Install {
        dir: PathBuf,
    },
    Run {
        #[arg(allow_hyphen_values = true)]
        command: String,
        cwd_file: Option<String>,
    },
}

#[derive(Parser)]
pub(crate) struct Args {
    #[command(subcommand)]
    action: Action,
    #[arg(long)]
    config: Option<PathBuf>,
}

impl Args {
    pub(crate) fn into_parts(self) -> (Option<PathBuf>, Action) {
        (self.config, self.action)
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Name {
    Antigravity,
    Claude,
    Codex,
}

impl Name {
    pub(crate) fn client(self) -> &'static dyn Protocol {
        match self {
            Self::Antigravity => antigravity(),
            Self::Claude => claude(),
            Self::Codex => codex(),
        }
    }
}

pub(crate) fn config_path(explicit: Option<&Path>) -> PathBuf {
    explicit.map_or_else(|| exe().with_extension("yaml"), Path::to_path_buf)
}

#[expect(
    clippy::expect_used,
    reason = "the running executable always has a path"
)]
pub(crate) fn exe() -> PathBuf {
    env::current_exe().expect("current executable path")
}

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use hook::client::{Protocol, antigravity, claude, codex};

use crate::xdg::NAME;

#[derive(Subcommand)]
pub(crate) enum Action {
    Guard {
        protocol: Name,
    },
    Install {
        dir: Option<PathBuf>,
    },
    Run {
        #[arg(allow_hyphen_values = true)]
        command: String,
        cwd_file: Option<String>,
    },
}

#[derive(Parser)]
#[command(name = NAME, version)]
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

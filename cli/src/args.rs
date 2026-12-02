use std::path::{Path, PathBuf};

use clap::Parser;

#[derive(Parser)]
pub(crate) struct Args {
    #[arg(long)]
    config: PathBuf,
}

impl Args {
    pub(crate) fn config(&self) -> &Path {
        &self.config
    }
}

//! tracearch-core - CLI argument parser.

use std::path::PathBuf;
use clap::{Parser, Subcommand};
use uuid::Uuid;
use crate::config::Config;
use crate::storage::Storage;
use crate::storage::StorageError;

#[derive(Parser)]
#[command(name = "tracearch", about = "Tracearch: local-first PCB EDA")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new workspace
    Init {
        /// Path to the workspace directory
        #[arg(short, long, default_value = ".")]
        path: PathBuf,
    },

    /// Open or create a design
    New {
        /// Design name
        name: String,
        /// Design ID (auto-generated if omitted)
        #[arg(long)]
        id: Option<String>,
    },

    /// Run verification (DRC/ERC)
    Verify {
        /// Design ID
        #[arg(short, long)]
        design: String,
        /// Rule subset: drc, erc, all
        #[arg(short, long, default_value = "all")]
        rules: String,
    },

    /// Copilot: suggest a fix for a violation
    Copilot {
        /// Design ID
        design: String,
        /// Violation ID
        violation: String,
    },

    /// List designs
    List,

    /// Remove a design
    Remove {
        #[arg(short, long)]
        force: bool,
        design: String,
    },
}

impl Cli {
    pub fn run(self) -> Result<(), Error> {
        match self.command {
            Commands::Init { path } => {
                let root = PathBuf::from(path);
                std::fs::create_dir_all(&root).map_err(|e| Error::Io(e))?;
                let cfg_path = root.join("config.yaml");
                if !cfg_path.exists() {
                    std::fs::write(&cfg_path, "# tracearch config\n").map_err(Error::Io)?;
                }
                println!("initialized tracearch workspace at {}", root.display());
            }
            Commands::New { name, id } => {
                let id = id.unwrap_or_else(|| Uuid::new_v4().to_string());
                let storage = Storage::open(Config::load().db_path)?;
                storage.save_design(&name, &id)?;
                println!("created design '{}' (id: {})", name, id);
            }
            Commands::Verify { design, rules } => {
                println!("verify: design={} rules={}", design, rules);
                // TODO: run the actual EDA engine
            }
            Commands::Copilot { design, violation } => {
                println!("copilot: design={} violation={}", design, violation);
                // TODO: consult the local LLM
            }
            Commands::List => {
                println!("designs:");
                for (id, name) in Storage::open(Config::load().db_path)?.list_designs()? {
                    println!("- {} ({})", name, id);
                }
            }
            Commands::Remove { force, design } => {
                if !force {
                    println!("refusing to delete without --force; re-run with --force");
                    return Ok(());
                }
                let storage = Storage::open(Config::load().db_path)?;
                storage.delete_design(&design)?;
                println!("removed design '{}'", design);
            }
        }
        Ok(())
    }
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("io: {0}")]
    Io(std::io::Error),
    #[error("storage: {0}")]
    Storage(StorageError),
}

impl From<StorageError> for Error {
    fn from(e: StorageError) -> Self {
        Error::Storage(e)
    }
}

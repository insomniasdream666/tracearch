//! tracearch-core - CLI entry point.
//!
//! Bootstrap for the tracearch CLI. The library exposes `Cli::run`
//! which contains the full command dispatcher.

use clap::Parser;
use tracearch_core::cli::Cli;

fn main() {
    let cli = Cli::parse();
    if let Err(e) = cli.run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

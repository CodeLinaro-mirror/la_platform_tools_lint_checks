//! Generates lint baseline files from lint report xml output
mod cli;
mod commands;
mod files;
mod model;

use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::ClearExistingBaselines(args)) => {
            commands::clear::clear_existing_baselines(args)
        }
        Some(Commands::Run) | None => commands::run::run(cli.run_args),
    }
}

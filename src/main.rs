use std::process::exit;

use clap::Parser;

mod args;
mod chunk;
mod chunk_type;
mod commands;
mod png;

pub type Error = Box<dyn std::error::Error>;
pub type Result<T> = std::result::Result<T, Error>;

fn main() -> Result<()> {
    let cli = args::Cli::parse();

    commands::handle_command(&cli.command).unwrap_or_else(|err| {
        eprintln!("Error: {}", err);
        exit(1);
    });

    Ok(())
}

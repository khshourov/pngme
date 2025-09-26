use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Encode(EncodeArgs),
    Decode(DecodeArgs),
    Remove(RemoveArgs),
    Print(PrintArgs),
}

#[derive(Debug, Args)]
#[command(about = "Encode a message to a chunk-type")]
pub struct EncodeArgs {
    #[arg(help = "Input PNG file path", required = true)]
    pub file_path: PathBuf,

    #[arg(help = "A valid PNG chunk-type", required = true)]
    pub chunk_type: String,

    #[arg(help = "Encoded message", required = true)]
    pub message: String,

    #[arg(help = "Ouput PNG file path", required = false)]
    pub output_file: Option<PathBuf>,
}

#[derive(Debug, Args)]
#[command(about = "Decode data for a chunk-type")]
pub struct DecodeArgs {
    #[arg(help = "Input PNG file path", required = true)]
    pub file_path: PathBuf,

    #[arg(help = "A valid PNG chunk-type", required = true)]
    pub chunk_type: String,
}

#[derive(Debug, Args)]
#[command(about = "Remove a chunk-type")]
pub struct RemoveArgs {
    #[arg(help = "Input PNG file path", required = true)]
    pub file_path: PathBuf,

    #[arg(help = "A valid PNG chunk-type", required = true)]
    pub chunk_type: String,
}

#[derive(Debug, Args)]
#[command(about = "Print the PNG file")]
pub struct PrintArgs {
    #[arg(help = "Input PNG file path", required = true)]
    pub file_path: PathBuf,
}

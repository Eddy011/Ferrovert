use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

/// A simple CLI tool for processing files.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input file
    #[arg()]
    input: PathBuf,
    /// Output file
    #[arg(short = 'o', long = "Output", default_value = "")]
    output: String,
}

/// Reads the contents of a file and returns it as a vector of bytes.
/// Temporary function until the core library is implemented.
/// FIXME: change after core
fn read_file(path: &Path) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("Failed to read file: {}", path.to_str().unwrap()))?;

    if bytes.is_empty() {
        anyhow::bail!("File is empty: {}", path.to_str().unwrap());
    }

    Ok(bytes)
}

///Placeholder code until the core library is implemented
fn main() -> Result<()> {
    let args = Args::parse();
    let input = read_file(&args.input)?;
    println!("Input file size: {} bytes", input.len());
    if args.output.is_empty() {
        println!(
            "Output file path not set. Using default output directory, and random file name. Will be printed to console."
        );
    }
    println!("No core library functionality implemented yet.");
    println!("exiting...");
    Ok(())
}

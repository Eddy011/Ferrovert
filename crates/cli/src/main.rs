use std::path::Path;
use clap::Parser;
use anyhow::{Context, Result};


/// A simple CLI tool for processing files.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input file
    #[arg(short)]
    i: String,
    /// Output file
    #[arg(short)]
    o: String,
}

/// Reads the contents of a file and returns it as a vector of bytes.
/// Temporary function until the core library is implemented.
/// FIXME: change after core
fn read_file(path: &str) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path).with_context(|| format!("Failed to read file: {}", path))?;

    if bytes.is_empty() {
        anyhow::bail!("File is empty: {}", path);
    }

    Ok(bytes)
}

///Placeholder code until the core library is implemented
fn main() -> Result<()> {
    let args = Args::parse();
    let input = read_file(&args.i)?;
    println!("Input file size: {} bytes", input.len());
    println!("No core library functionality implemented yet.");
    println!("exiting...");
    Ok(())
}

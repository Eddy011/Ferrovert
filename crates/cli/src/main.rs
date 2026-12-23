use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use ferrovert_core::convert;
use ferrovert_core::format::Format;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    /// Input file
    #[arg(short = 'i', long = "Input")]
    input: PathBuf,
    /// Output file
    #[arg(short = 'o', long = "Output", default_value = "")]
    output: String,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Convert DOCX to PDF")]
    DocxPdf,
    #[command(about = "Debug DOCX file")]
    DocxDebug,
}

/// Reads the contents of a file and returns it as a vector of bytes.
/// Temporary function until the core library is implemented.
fn read_file(path: &Path) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("Failed to read file: {}", path.to_str().unwrap()))?;

    if bytes.is_empty() {
        anyhow::bail!("File is empty: {}", path.to_str().unwrap());
    }

    Ok(bytes)
}

///Placeholder code until the core library is implemented
fn main() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();
    let input = read_file(&cli.input)?;
    println!("Converting file: {}", cli.input.to_str().unwrap());
    match &cli.command {
        Commands::DocxPdf => {
            let output = convert(&input, Format::Docx, Format::Pdf)
                .with_context(|| "Failed to convert DOCX to PDF")?;

            write(&cli, output)?;
            Ok(())
        }
        Commands::DocxDebug => {
            let output = convert(&input, Format::Docx, Format::Debug)
                .with_context(|| "Failed to convert DOCX to Debug format")?;
            let output_str = String::from_utf8(output)?;
            debug_write(&cli, output_str)?;
            Ok(())
        }
        unreachable => {
            println!("Unsupported command. Please use help to see available commands.");
            Err(anyhow::anyhow!("Unsupported command."))
        }
    }
}

fn write(cli: &Cli, output: Vec<u8>) -> Result<()> {
    if cli.output.is_empty() {
        println!("Output file path not set. Printing output to console.");
        println!("Output bytes: {:?}", output);
    } else {
        std::fs::write(&cli.output, &output)
            .with_context(|| format!("Failed to write output file: {}", cli.output))?;
        println!("Output written to: {}", cli.output);
    }
    Ok(())
}

fn debug_write(cli: &Cli, output: String) -> Result<()> {
    if cli.output.is_empty() {
        println!("Output file path not set. Printing output to console.");
        println!("Output String: {:?}", output);
    } else {
        std::fs::write(&cli.output, &output)
            .with_context(|| format!("Failed to write output file: {}", cli.output))?;
        println!("Output written to: {}", cli.output);
    }
    Ok(())
}

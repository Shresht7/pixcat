#![doc = include_str!("../README.md")]

use anyhow::Context;
use clap::Parser;

mod ascii;
mod helpers;
mod unicode;

/// Represents the command-line arguments for the application, parsed using the [`clap`] crate.
#[derive(Debug, Parser)]
pub struct Args {
    /// The path to the image file
    file: std::path::PathBuf,

    /// Whether to render the image as Unicode
    #[arg(short, long, group = "renderer")]
    unicode: bool,

    /// Whether to render the image as ASCII art
    #[arg(short, long, group = "renderer")]
    ascii: bool,
}

/// The main entrypoint of the application
fn main() {
    // Parse the command-line arguments
    let args = Args::parse();

    // Run the main logic of the application
    if let Err(e) = run(&args) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

/// The main logic of the application
fn run(args: &Args) -> anyhow::Result<()> {
    // Check if the file exists
    if !args.file.exists() {
        anyhow::bail!("File does not exist: {}", args.file.display());
    }

    // Open the image file
    let img =
        image::open(&args.file).context(format!("failed to open image {}", args.file.display()))?;

    // Retrieve the terminal size
    let (cols, _) = helpers::terminal_size()?;

    // Render the image as requested
    let renderer = match args.ascii {
        true => "ascii",
        false => "unicode",
    };
    match renderer {
        "unicode" => {
            let s = unicode::render(img, cols);
            println!("{s}");
        }
        "ascii" => {
            let s = ascii::render(img, cols);
            println!("{s}");
        }
        _ => {
            eprintln!("Unknown renderer: {}", renderer);
            std::process::exit(1);
        }
    }
    Ok(())
}

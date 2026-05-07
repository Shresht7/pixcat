#![doc = include_str!("../README.md")]

use anyhow::Context;
use clap::Parser;

mod helpers;
mod renderer;

/// Represents the command-line arguments for the application, parsed using the [`clap`] crate.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// The path to the image file
    file: std::path::PathBuf,

    /// The width of the rendered image in characters (optional. defaults to the terminal width)
    #[arg(short, long)]
    width: Option<usize>,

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

    // Determine the width of the rendered image, using the provided width or the terminal width
    let cols = args.width.unwrap_or(cols as usize) as u16;

    // Render the image as requested
    let renderer = match args.ascii {
        true => "ascii",
        false => "unicode",
    };
    match renderer {
        "unicode" => {
            let s = renderer::unicode::render(img, cols);
            println!("{s}");
        }
        "ascii" => {
            let s = renderer::ascii::render(img, cols);
            println!("{s}");
        }
        _ => {
            eprintln!("Unknown renderer: {}", renderer);
            std::process::exit(1);
        }
    }
    Ok(())
}

#![doc = include_str!("../README.md")]

use anyhow::Context;
use clap::Parser;

use crate::renderer::{Renderer, TerminalImageRenderer};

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
    width: Option<u16>,

    /// The renderer to use to render the image onto the terminal.
    #[arg(short, long, default_value_t = Renderer::Unicode)]
    renderer: Renderer,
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
    let cols = args.width.unwrap_or(cols);

    // Render the image as requested
    let output = args.renderer.render(&img, cols);
    println!("{output}");

    Ok(())
}

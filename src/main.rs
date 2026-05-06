use anyhow::Context;
use clap::Parser;
use image::GenericImageView;

#[derive(Debug, Parser)]
pub struct Args {
    /// The path to the image file
    file: std::path::PathBuf,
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

    // Do something with the image (for now)
    let (width, height) = img.dimensions();
    println!("Image dimensions: {}x{}", width, height);

    Ok(())
}

use anyhow::Context;
use clap::Parser;
use image::GenericImageView;

mod helpers;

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

    // Retrieve the terminal size
    let (cols, _) = helpers::terminal_size()?;

    // Render the image as requested
    let s = render_unicode(img, cols);
    println!("{s}");

    Ok(())
}

/// Render the image as a string of Unicode characters that can be printed to the terminal.
fn render_unicode(img: image::DynamicImage, cols: u16) -> String {
    let mut s = String::new();

    let img = helpers::resize_img_for_terminal(&img, cols as u32);

    let (width, height) = img.dimensions();
    s.push_str(&format!("{}x{}\n", width, height));

    return s;
}

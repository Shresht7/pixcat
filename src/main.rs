use clap::Parser;
use image::GenericImageView;

#[derive(Debug, Parser)]
pub struct Args {
    /// The path to the image file
    file: std::path::PathBuf,
}

fn main() {
    // Parse the command-line arguments
    let args = Args::parse();

    // Check if the file exists
    if !args.file.exists() {
        eprintln!("Error: File does not exist: {}", args.file.display());
        std::process::exit(1);
    }

    // Check if the file is a valid image
    let img = match image::open(&args.file) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    // Do something with the image (for now)
    let (width, height) = img.dimensions();
    println!("Image dimensions: {}x{}", width, height);
}

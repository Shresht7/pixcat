use clap::Parser;

#[derive(Debug, Parser)]
pub struct Args {
    /// The path to the image file
    file: std::path::PathBuf,
}

fn main() {
    let args = Args::parse();
    println!("File path: {}", args.file.display());
}

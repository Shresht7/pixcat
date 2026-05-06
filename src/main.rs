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

/// Render the image as a string of Unicode characters (with ANSI color codes) that can be printed to the terminal to display the image.
///
/// Uses the "upper half block" Unicode character (▀) to paint the "upper half" of a terminal cell with ANSI foreground color
/// and the "lower half" just forwards the ANSI background color, allowing us to effectively use two pixels per terminal cell
/// to achieve a higher resolution image display in the terminal while maintaining the aspect ratio of the original image.
fn render_unicode(img: image::DynamicImage, cols: u16) -> String {
    let mut s = String::new();

    // Resize the image to fit within the terminal width while maintaining the aspect ratio
    let img = helpers::resize_img_for_terminal(&img, cols as u32);

    // Get the dimensions of the resized image
    let (width, height) = img.dimensions();

    // Iterate over the pixels of the resized image, processing two rows at a time (for the upper and lower halves of the terminal unicode cells)
    for y in (0..height).step_by(2) {
        for x in 0..width {
            // Get the pixel values for the upper and lower halves of the terminal unicode cell
            let upper_pixel = img.get_pixel(x, y);
            let lower_pixel = match y + 1 < height {
                true => img.get_pixel(x, y + 1),
                false => image::Rgba([0, 0, 0, 255]), // If there is no lower pixel (i.e., we're on the last row), use a black pixel
            };

            // TODO: Extract the ANSI stuff into a helper module

            let cell = format_cell(upper_pixel, lower_pixel);
            s.push_str(&cell);
        }

        // Reset the ANSI escape codes after each row to prevent color bleeding
        s.push_str(ANSI_RESET);
        s.push('\n');
    }

    return s;
}

/// Formats a single terminal cell by combining the upper and lower pixel colorsinto ANSI escape codes
/// along with the upper half block (▀) Unicode character to create a colored cell that represents two pixels (stacked vertically) of the image in the terminal.
fn format_cell(upper_pixel: image::Rgba<u8>, lower_pixel: image::Rgba<u8>) -> String {
    // Uses the ANSI foreground color with upper half block (▀) to set the color of the upper half of the cell
    let upper_color = format!(
        "\x1b[38;2;{};{};{}m",
        upper_pixel[0], upper_pixel[1], upper_pixel[2]
    );
    // Uses the ANSI background color to set the color of the lower half of the cell
    let lower_color = format!(
        "\x1b[48;2;{};{};{}m",
        lower_pixel[0], lower_pixel[1], lower_pixel[2]
    );

    // Append the combined ANSI escape codes and the Unicode character for the half block to the output string
    format!("{}{}▀", upper_color, lower_color)
}

/// ANSI escape code to reset all attributes (colors, styles, etc.) to their defaults
const ANSI_RESET: &str = "\x1b[0m";

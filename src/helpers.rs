use anyhow::Context;
use image::{DynamicImage, GenericImageView, imageops::FilterType};

/// Retrieve the size of the terminal (columns, rows)
pub(crate) fn terminal_size() -> anyhow::Result<(u16, u16)> {
    crossterm::terminal::size().context("failed to get terminal size")
}

/// Resize the image to fit within the terminal width while maintaining the aspect ratio.
///
/// Note: Accounts for the fact that terminal cells are typically taller than they are wide (roughly 2:1) by adjusting the height accordingly.
/// This ensures that the image maintains its aspect ratio when displayed in the terminal, preventing it from appearing stretched or squished.
///
/// # Arguments
///
/// * `img` - The original image to be resized.
/// * `target_width` - The desired width of the resized image, typically based on the terminal's column count.
///
/// # Returns
///
/// A new [`DynamicImage`] that has been resized to fit within the specified width while maintaining the aspect ratio for terminal display.
pub fn resize_img_for_terminal(img: &DynamicImage, target_width: u32) -> DynamicImage {
    let (original_width, original_height) = img.dimensions();

    // Note: Terminal cells are typically taller than they are wide (roughly 2:1), so we need to account for that when resizing
    // We double the number of rows to maintain the aspect ratio of the image when displayed in the terminal
    const HEIGHT_ADJUSTMENT_FACTOR: f32 = 2.0;

    // Use the target width to determine the scaling factor
    let scale = (target_width as f32) / (original_width as f32);

    // Calculate the target height based on the original height and the scaling factor, adjusted for the terminal's aspect ratio
    let target_height = (original_height as f32 * scale * HEIGHT_ADJUSTMENT_FACTOR) as u32;

    // Resize the image to fit within the terminal width while maintaining the aspect ratio
    img.resize_exact(target_width, target_height, FilterType::Lanczos3)
}

/// Helper module for generating ANSI escape codes
pub(crate) mod ansi {
    /// ANSI escape code to reset all attributes (colors, styles, etc.) to their defaults
    pub(crate) const RESET: &str = "\x1b[0m";

    /// Generates an ANSI escape code for setting the foreground color using RGB values.
    pub(crate) fn fg_color(r: u8, g: u8, b: u8) -> String {
        format!("\x1b[38;2;{};{};{}m", r, g, b)
    }

    /// Generates an ANSI escape code for setting the background color using RGB values.
    pub(crate) fn bg_color(r: u8, g: u8, b: u8) -> String {
        format!("\x1b[48;2;{};{};{}m", r, g, b)
    }
}

pub mod colors {
    use image::Rgba;

    /// Composites a foreground color (with alpha) over a background color to produce the resulting color that should be displayed in the terminal.
    pub fn composite(color: Rgba<u8>, background: [u8; 3]) -> [u8; 3] {
        let alpha = color[3] as f32 / 255.0;
        let alpha_inverse = 1.0 - alpha;

        [
            (color[0] as f32 * alpha + background[0] as f32 * alpha_inverse) as u8,
            (color[1] as f32 * alpha + background[1] as f32 * alpha_inverse) as u8,
            (color[2] as f32 * alpha + background[2] as f32 * alpha_inverse) as u8,
        ]
    }
}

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
/// * `height_adjustment_factor` - A factor to adjust the height calculation to account for the aspect ratio of terminal characters,
///
/// # Returns
///
/// A new [`DynamicImage`] that has been resized to fit within the specified width while maintaining the aspect ratio for terminal display.
pub(crate) fn resize_image_for_terminal(
    img: &DynamicImage,
    target_width: u16,
    height_adjustment_factor: f32,
) -> DynamicImage {
    // Get the original dimensions of the image
    let (original_width, original_height) = img.dimensions();

    // Determine the original aspect ratio of the image
    let aspect_ratio = original_width as f32 / original_height as f32;

    // Calculate the target height based on the target width and
    // the original aspect ratio adjusted by the height adjustment factor to account for the fact that
    // terminal characters are typically taller than they are wide (roughly 2:1),
    // which helps maintain the aspect ratio of the original image when rendered in the terminal
    let target_height =
        (target_width as f32 / aspect_ratio * height_adjustment_factor).round() as u16;

    // Resize the image to fit within the terminal width while maintaining the aspect ratio
    img.resize_exact(
        target_width as u32,
        target_height as u32,
        FilterType::Lanczos3,
    )
}

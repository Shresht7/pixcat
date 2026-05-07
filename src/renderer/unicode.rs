use image::GenericImageView;

use crate::helpers;
use crate::helpers::ansi;
use crate::helpers::colors;

/// A renderer that converts an image into a string of Unicode characters
/// (with ANSI color codes) that can be printed to the terminal to display the image.
#[derive(Debug, Clone)]
pub struct UnicodeRenderer;

/// The Unicode character used to represent the upper half of a terminal cell,
/// allowing us to effectively use two pixels per terminal cell for higher resolution image display in the terminal.
const UPPER_HALF_BLOCK: char = '▀';

impl super::TerminalImageRenderer for UnicodeRenderer {
    /// Render the image as a string of Unicode characters (with ANSI color codes) that can be printed to the terminal to display the image.
    ///
    /// Uses the "upper half block" Unicode character (▀) to paint the "upper half" of a terminal cell with ANSI foreground color
    /// and the "lower half" just forwards the ANSI background color, allowing us to effectively use two pixels per terminal cell
    /// to achieve a higher resolution image display in the terminal while maintaining the aspect ratio of the original image.
    fn render(&self, img: &image::DynamicImage, cols: u16) -> String {
        let mut s = String::new();

        // A factor to adjust the height of the image to account for the fact that terminal characters are typically twice as tall as they are wide.
        // Normally, you would set this to 0.5 to maintain the aspect ratio of the original image when rendered in the terminal, but since we're using half-block characters,
        // the math works out such that we don't need any additional height adjustment.
        const HEIGHT_ADJUSTMENT_FACTOR: f32 = 1.0;

        // Resize the image to fit within the terminal width while maintaining the aspect ratio
        let img = helpers::resize_image_for_terminal(img, cols, HEIGHT_ADJUSTMENT_FACTOR);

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
            s.push_str(ansi::RESET);
            s.push('\n');
        }

        return s;
    }
}

/// Formats a single terminal cell by combining the upper and lower pixel colors into ANSI escape codes
/// along with the upper half block (▀) Unicode character to create a colored cell that represents two pixels (stacked vertically) of the image in the terminal.
fn format_cell(upper_pixel: image::Rgba<u8>, lower_pixel: image::Rgba<u8>) -> String {
    // To handle transparency, we composite the pixel color onto a (black) background before rendering instead of simply dropping the alpha channel,
    // which allows us to preserve the visual appearance of transparent pixels in the terminal output
    // TODO: This should probably take into account the actual background color of the terminal instead of just assuming black
    let terminal_background = [0, 0, 0];

    // Uses the ANSI foreground color with upper half block (▀) to set the color of the upper half of the cell
    let upper_color = colors::composite(upper_pixel, terminal_background);
    let upper_color = ansi::fg_color(upper_color[0], upper_color[1], upper_color[2]);

    // Uses the ANSI background color to set the color of the lower half of the cell
    let lower_color = colors::composite(lower_pixel, terminal_background);
    let lower_color = ansi::bg_color(lower_color[0], lower_color[1], lower_color[2]);

    // Append the combined ANSI escape codes and the Unicode character for the half block to the output string
    format!("{}{}{}", upper_color, lower_color, UPPER_HALF_BLOCK)
}

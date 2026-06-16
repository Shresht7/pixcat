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
pub fn resize_image_for_terminal(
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

    /// Calculates the perceived lightness of a pixel
    ///
    /// The perceived lightness is a measure of how bright a pixel appears to the human eye,
    /// taking into account the non-linear response of the human eye to different levels of brightness.
    ///
    /// # References
    ///
    /// - https://stackoverflow.com/a/56678483
    /// - https://en.wikipedia.org/wiki/Relative_luminance
    pub(crate) fn calculate_perceived_lightness(pixel: Rgba<u8>) -> f32 {
        let [r, g, b, _] = pixel.0;

        // ** See https://stackoverflow.com/a/56678483

        // Normalize the RGB values to the range [0, 1]
        let r = r as f32 / 255.0;
        let g = g as f32 / 255.0;
        let b = b as f32 / 255.0;

        // Apply the sRGB to linear conversion to each color channel
        let r = srgb_to_linear(r);
        let g = srgb_to_linear(g);
        let b = srgb_to_linear(b);

        // Calculate the luminance and then the perceived lightness of the pixel
        let l = luminance(r, g, b);
        compute_perceived_brightness(l)
    }

    /// Converts an sRGB color value to a linear value
    pub(crate) fn srgb_to_linear(c: f32) -> f32 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// Calculates the luminance of a pixel based on its linear RGB values
    pub(crate) fn luminance(r: f32, g: f32, b: f32) -> f32 {
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Calculates the perceived lightness of a pixel based on its luminance
    /// The perceived lightness is a measure of how bright a pixel appears to the human eye,
    /// taking into account the non-linear response of the human eye to different levels of brightness.
    pub(crate) fn compute_perceived_brightness(luminance: f32) -> f32 {
        if luminance <= 0.008856 {
            luminance * 903.3
        } else {
            luminance.powf(1.0 / 3.0) * 116.0 - 16.0
        }
    }
}

pub mod base64 {

    /// The set of characters used for base64 encoding,
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(bytes: &[u8]) -> String {
        // Base64 encodes every 3 bytes of input into 4 characters of output,
        // so we can calculate the required capacity for the output string in advance to avoid reallocations.
        let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);

        let mask = 0x3F; // Mask to extract 6 bits (0011 1111)

        for chunk in bytes.chunks(3) {
            let byte0 = chunk[0] as usize;
            let byte1 = chunk.get(1).copied().unwrap_or(0) as usize;
            let byte2 = chunk.get(2).copied().unwrap_or(0) as usize;

            // Combine the three bytes into a single 24-bit number
            let n = (byte0 << 16) | (byte1 << 8) | byte2;

            // Extract the 6-bit segments and map them to the corresponding characters in the CHARSET
            out.push(CHARSET[(n >> 18) as usize] as char);
            out.push(CHARSET[(n >> 12 & mask) as usize] as char);
            out.push(if chunk.len() > 1 {
                CHARSET[(n >> 6 & mask) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                CHARSET[(n & mask) as usize] as char
            } else {
                '='
            });
        }

        out
    }

    #[cfg(test)]
    mod tests {
        use super::encode;

        #[test]
        fn test_encode() {
            assert_eq!(encode(b""), "");
            assert_eq!(encode(b"f"), "Zg==");
            assert_eq!(encode(b"fo"), "Zm8=");
            assert_eq!(encode(b"foo"), "Zm9v");
            assert_eq!(encode(b"foob"), "Zm9vYg==");
            assert_eq!(encode(b"fooba"), "Zm9vYmE=");
            assert_eq!(encode(b"foobar"), "Zm9vYmFy");
        }
    }
}

use image::{DynamicImage, GenericImageView, Rgba};

use crate::helpers::{self, ansi};

#[derive(Debug, Clone)]
pub struct AsciiRenderer;

const GRADIENT: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

// TODO?: Allow the user to select from different gradients and even specify their own gradients.
// const GRADIENT: &[u8] = b" .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

// TODO: Add an option for these block characters
// const GRADIENT: [char; 10] = [' ', '░', '▒', '▓', '█', '█', '█', '█', '█', '█'];

impl super::TerminalImageRenderer for AsciiRenderer {
    fn render(&self, img: &DynamicImage, cols: u16) -> String {
        let mut s = String::new();

        // A factor to adjust the height of the image to account for the fact that terminal characters are typically twice as tall as they are wide (2:1).
        const HEIGHT_ADJUSTMENT_FACTOR: f32 = 0.5;

        // Resize the image to fit within the terminal width while maintaining the aspect ratio
        let img = helpers::resize_image_for_terminal(&img, cols, HEIGHT_ADJUSTMENT_FACTOR);

        // Get the dimensions of the resized image
        let (width, height) = img.dimensions();

        // Iterate over the pixels of the resized image and convert each pixel to an ASCII character based on its luminance
        for y in 0..height {
            for x in 0..width {
                let pixel = img.get_pixel(x, y);
                let ascii = to_ascii(pixel);
                s.push_str(&ascii);
            }
            s.push('\n');
            s.push_str(ansi::RESET); // Reset ANSI escape codes at the end of each line to prevent color bleeding
        }

        return s;
    }
}

/// Converts a pixel to an ASCII character based on its perceived luminance
fn to_ascii(pixel: Rgba<u8>) -> String {
    let perceived_lightness = helpers::colors::calculate_perceived_lightness(pixel);
    let index = (perceived_lightness * (GRADIENT.len() - 1) as f32 / 100.0).round() as usize;
    let char = GRADIENT[index];
    let fg = ansi::fg_color(pixel[0], pixel[1], pixel[2]);
    format!("{}{}", fg, char)
}

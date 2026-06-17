use image::GenericImageView;

use crate::helpers;

// Note: This is a minimal implementation  as of now

// Application Programming Command (APC): <ESC>_G<control_data>;<payload><ESC>\

// Control Data Parameters:
// a=T: transmit and display the image immediately
// f=32: 32 bits per pixel (RGBA) | 24 bits per pixel (RGB) | 100 for PNG
// s=<width>: width of the image in pixels (first chunk only)
// v=<height>: height of the image in pixels (first chunk only)
// m=<more>: 1 if there are more chunks to follow, 0 if this is the last chunk

/// https://sw.kovidgoyal.net/kitty/graphics-protocol/
pub struct KittyRenderer;

impl super::TerminalImageRenderer for KittyRenderer {
    /// https://sw.kovidgoyal.net/kitty/graphics-protocol/
    fn render(&self, img: &image::DynamicImage, width: u16) -> String {
        // Since the Kitty graphics protocol works with pixels rather than character cells, we don't need to perform any quantization
        // Still should resize the image to fit within the terminal screen.

        /// The number of pixels per terminal cell.
        /// FIXME: This is arbitrary and hacky as of now. Try to determine the actual pixels of the terminal for the width
        const PIXELS_PER_CELL: u16 = 10;
        let width = width * PIXELS_PER_CELL;

        // Resize the image to fit within the terminal width while maintaining the aspect ratio
        let img = helpers::resize_image_for_terminal(img, width, 1.0);

        // Get the dimensions of the resized image
        let (width, height) = img.dimensions();

        // Flatten the raw RGBA bytes
        let raw: Vec<u8> = img.pixels().flat_map(|(_, _, px)| px.0).collect();

        // Encode the raw bytes in base64
        let encoded = helpers::base64::encode(&raw);

        // Chunk the encoded string into pieces of at most 4096 bytes (the maximum size of a single chunk in the Kitty graphics protocol)
        const CHUNK_SIZE: usize = 4096;
        let chunks: Vec<&str> = encoded
            .as_bytes()
            .chunks(CHUNK_SIZE)
            .map(|chunk| std::str::from_utf8(chunk).unwrap())
            .collect();

        // Construct the final string to be printed to the terminal using the Kitty graphics protocol
        let mut s = String::new();
        let total = chunks.len();
        for (i, chunk) in chunks.into_iter().enumerate() {
            let more = if i == total - 1 { 0 } else { 1 };

            if i == 0 {
                // First chunk carries the metadata
                s.push_str(&format!(
                    "\x1b_Ga=T,f=32,s={width},v={height},m={more};{chunk}\x1b\\",
                ));
            } else {
                s.push_str(&format!("\x1b_Gm={more};{chunk}\x1b\\"));
            }
        }
        s.push('\n'); // Add a newline at the end to ensure the image is displayed immediately

        return s;
    }
}

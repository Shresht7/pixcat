use image::DynamicImage;

use crate::helpers::colors::QuantizedImage;

pub struct SixelRenderer;

impl super::TerminalImageRenderer for SixelRenderer {
    fn render(&self, img: &DynamicImage, width: u16) -> String {
        // Sixel works with pixels rather than character cells, so we still need to scale the width to pixels. The height will be scaled automatically to maintain the aspect ratio.
        // FIXME: This is arbitrary and hacky as of now. Try to determine the actual pixels of the terminal for the width
        const PIXELS_PER_CELL: u16 = 10;
        let width = width * PIXELS_PER_CELL;
        let height_adjustment_factor = 1.0; // Sixel has a 1:1 pixel aspect ratio, so we don't need to adjust the height

        // Resize the image to fit within the terminal width while maintaining the aspect ratio
        let img = crate::helpers::resize_image_for_terminal(img, width, height_adjustment_factor);

        let sample_factor = 10; // Sample every 10th pixel for dithering
        let max_colors = 256; // Sixel supports a maximum of 256 colors

        // Quantize the image to a limited number of colors (Sixel supports a maximum of 256 colors)
        let quantized_img = crate::helpers::colors::quantize(&img, sample_factor, max_colors);

        // Render the quantized image as a Sixel string
        Self::encode_sixel(&quantized_img)
    }
}

impl SixelRenderer {
    /// Encode a quantized image into a Sixel string
    fn encode_sixel(qimg: &QuantizedImage) -> String {
        let mut out = String::new();

        // DCS (Device Control String <ESC>Pq) header - enters sixel mode
        out.push_str("\x1bPq");

        // Raster attributes: 1:1 pixel aspect ratio, then width;height
        out.push_str(&format!("\"1;1;{};{}", qimg.width, qimg.height));

        // Define the palette: #<index>;2;<r%>;<g%>;<b%>
        // Sixel uses 0-100 percentages for color instead of 0-255
        for (i, [r, g, b]) in qimg.palette.iter().enumerate() {
            let r = (*r as f32 / 255.0 * 100.0).round() as u8;
            let g = (*g as f32 / 255.0 * 100.0).round() as u8;
            let b = (*b as f32 / 255.0 * 100.0).round() as u8;
            out.push_str(&format!("#{};2;{};{};{};", i, r, g, b));
        }

        // Sixel encodes the image in bands of 6 rows at a time, with each column represented as a 6-bit value (one bit per row).
        // Each color is encoded separately, and the colors are overlaid on top of each other.
        // The "$" character is used to return to the beginning of the band for the next color, and the "-" character is used to move to the next band.

        // Calculate the number of 6-row bands needed to cover the entire image
        let n_bands = (qimg.height as usize).div_ceil(6);

        for band in 0..n_bands {
            let row_start = band * 6;
            let row_end = (row_start + 6).min(qimg.height as usize);

            // Determine which colors are actually present in this band by checking the indices of the pixels in the rows of this band and skip the rest
            let mut present = vec![false; qimg.palette.len()];
            for row in row_start..row_end {
                for &idx in &qimg.indices[row] {
                    present[idx as usize] = true;
                }
            }
            // Collect the indices of only the present colors into a vector for iteration
            let present_colors: Vec<usize> = present
                .iter()
                .enumerate()
                .filter(|&(_, &p)| p == true)
                .map(|(i, _)| i)
                .collect();

            // For each present color, build the sixel data for this band and append it to the output string
            for (i, &color_idx) in present_colors.iter().enumerate() {
                // Build the bitmask row for this color across the band's columns
                let mut sixel_data = Vec::with_capacity(qimg.width as usize);
                for col in 0..qimg.width as usize {
                    let mut bits: u8 = 0;
                    for (bit, row) in (row_start..row_end).enumerate() {
                        if qimg.indices[row][col] == color_idx as u8 {
                            bits |= 1 << bit;
                        }
                    }
                    sixel_data.push(bits);
                }

                out.push_str(&format!("#{color_idx}"));
                out.push_str(&Self::rle_encode(&sixel_data));

                // "$" = carriage return: go back to column 0 of THIS band
                // so the next color overlays the same rows. Only needed
                // between colors, not after the last one.
                if i < present_colors.len() - 1 {
                    out.push('$');
                }
            }

            out.push('-'); // "-" = move to the NEXT band (next 6 rows)
        }

        out.push_str("\x1b\\"); // ST (String Terminator <ESC>\) — exits sixel mode

        out
    }

    /// Run-length encode a row of sixel data to save space
    ///
    /// Sixel data is a sequence of 6-bit values (0-63) representing the on/off state of pixels in a column for a band of 6 rows.
    /// This function compresses runs of identical values using the RLE syntax supported by sixel (!<count><char>),
    /// which can significantly reduce the size of the output for large areas of uniform color.
    fn rle_encode(data: &[u8]) -> String {
        let mut out = String::new();

        let mut i = 0;
        while i < data.len() {
            let value = data[i];
            let mut run_len = 1;

            while i + run_len < data.len() && data[i + run_len] == value {
                run_len += 1;
            }

            // Converts the 6-bit mask (0-63) into the actual printable Sixel character range
            // Sixel characters run from ? (0x3F, representing 0) to ~ (0x7E, representing 63)
            // Adding 0x3F shifts the range from 0-63 to 0x3F-0x7E, which corresponds to the printable characters used for sixel encoding.
            let ch = (value + 0x3F) as char;

            // Only worth using RLE syntax if the run is long enough to
            // actually save bytes over just repeating the character.
            // "!4?" is 3 chars vs "????" at 4 chars, so 4 is the breakeven.
            if run_len >= 4 {
                out.push_str(&format!("!{run_len}{ch}"));
            } else {
                for _ in 0..run_len {
                    out.push(ch);
                }
            }

            i += run_len;
        }

        out
    }
}

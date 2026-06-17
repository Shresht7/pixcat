use color_quant::NeuQuant;
use image::{DynamicImage, GenericImageView, Rgba};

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

/// Represents a quantized image, which is an image that has been reduced to a limited number of colors.
pub struct QuantizedImage {
    /// The palette of colors used in the quantized image, represented as a vector of RGB triplets.
    pub palette: Vec<[u8; 3]>,
    /// The indices of the colors in the palette for each pixel in the quantized image, represented as a 2D vector of u8 values.
    pub indices: Vec<Vec<u8>>,
    /// The width of the quantized image in pixels.
    pub width: u32,
    /// The height of the quantized image in pixels.
    pub height: u32,
}

/// Quantizes an image to a limited number of colors using the [`NeuQuant`] algorithm.
///
/// # Arguments
///
/// - `img`: A reference to the image to be quantized, represented as a [`DynamicImage`].
/// - `sample_factor`: The sampling factor to use for the quantization process. A higher value will result in a faster quantization process but may produce a less accurate palette of colors. 1 - best quality (examine every pixel), 10 - good (examine every 10th pixel), 30 - fast (examine every 30th pixel)
/// - `max_colors`: The maximum number of colors to use in the quantized image.
///
/// # Returns
/// A [`QuantizedImage`] struct containing the palette of colors, the indices of the colors for each pixel, and the dimensions of the quantized image.
pub(crate) fn quantize(
    img: &DynamicImage,
    sample_factor: i32,
    max_colors: usize,
) -> QuantizedImage {
    let (width, height) = img.dimensions();

    // NeuQuant expects a flat array of RGB values, so we need to flatten the image color pixels (px: [r, g, b, a]) into a single vector of u8 values.
    let flat: Vec<u8> = img.pixels().flat_map(|(_, _, px)| px.0).collect();

    // NeuQuant is a neural network color quantizer
    let nq = NeuQuant::new(sample_factor, max_colors, &flat);

    // For every pixel, find the closest color in the quantized palette and store the index of that color in a 2D vector.
    // indices[y][x] = index of the color in the palette for pixel (x, y)
    let indices = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| {
                    let px = img.get_pixel(x, y);
                    nq.index_of(&px.0) as u8
                })
                .collect()
        })
        .collect();

    // The color map returned by NeuQuant is a flat array of RGB values, so we need to convert it into a vector of RGB triplets.
    // We drop the alpha channel ([i * 4 + 3]) since Sixel does not support transparency
    let color_map = nq.color_map_rgba();
    let palette = (0..max_colors)
        .map(|i| [color_map[i * 4], color_map[i * 4 + 1], color_map[i * 4 + 2]])
        .collect();

    // Return the quantized image as a struct containing the palette, indices, and dimensions.
    QuantizedImage {
        palette,
        indices,
        width,
        height,
    }
}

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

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

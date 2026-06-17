/// Helper module for generating ANSI escape codes
pub(crate) mod ansi;

pub(crate) mod colors;

mod terminal;
pub(crate) use terminal::{resize_image_for_terminal, terminal_size};

pub(crate) mod base64;

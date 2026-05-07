pub mod ascii;
pub mod unicode;

/// A trait that defines the interface for rendering an image on the terminal.
pub(crate) trait TerminalImageRenderer {
    fn render(&self, img: &image::DynamicImage, width: u16) -> String;
}

pub(crate) enum Renderer {
    Unicode(unicode::UnicodeRenderer),
    Ascii(ascii::AsciiRenderer),
}

impl TerminalImageRenderer for Renderer {
    fn render(&self, img: &image::DynamicImage, width: u16) -> String {
        match self {
            Renderer::Unicode(renderer) => renderer.render(img, width),
            Renderer::Ascii(renderer) => renderer.render(img, width),
        }
    }
}

pub mod ascii;
pub mod kitty;
pub mod sixel;
pub mod unicode;

/// A trait that defines the interface for rendering an image on the terminal.
pub(crate) trait TerminalImageRenderer {
    fn render(&self, img: &image::DynamicImage, width: u16) -> String;
}

/// An enum that represents the different renderers that can be used to render an image onto the terminal.
#[derive(Debug, Clone, clap::ValueEnum)]
pub(crate) enum Renderer {
    Auto,
    Unicode,
    Ascii,
    Kitty,
    Sixel,
}

impl TerminalImageRenderer for Renderer {
    fn render(&self, img: &image::DynamicImage, width: u16) -> String {
        match self {
            Renderer::Auto => {
                todo!("Automatically detect the best renderer based on the terminal capabilities")
            }
            Renderer::Unicode => unicode::UnicodeRenderer.render(img, width),
            Renderer::Ascii => ascii::AsciiRenderer.render(img, width),
            Renderer::Kitty => kitty::KittyRenderer.render(img, width),
            Renderer::Sixel => sixel::SixelRenderer.render(img, width),
        }
    }
}

impl std::fmt::Display for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Renderer::Auto => write!(f, "auto"),
            Renderer::Unicode => write!(f, "unicode"),
            Renderer::Ascii => write!(f, "ascii"),
            Renderer::Kitty => write!(f, "kitty"),
            Renderer::Sixel => write!(f, "sixel"),
        }
    }
}

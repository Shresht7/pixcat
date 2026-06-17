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
            Renderer::Unicode => unicode::UnicodeRenderer.render(img, width),
            Renderer::Ascii => ascii::AsciiRenderer.render(img, width),
            Renderer::Kitty => kitty::KittyRenderer.render(img, width),
            Renderer::Sixel => sixel::SixelRenderer.render(img, width),
            Renderer::Auto => auto_detect_renderer().render(img, width),
        }
    }
}

impl std::fmt::Display for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Renderer::Unicode => write!(f, "unicode"),
            Renderer::Ascii => write!(f, "ascii"),
            Renderer::Kitty => write!(f, "kitty"),
            Renderer::Sixel => write!(f, "sixel"),
            Renderer::Auto => write!(f, "auto"),
        }
    }
}

fn auto_detect_renderer() -> Renderer {
    if supports_kitty_graphics_protocol() {
        Renderer::Kitty
    } else if supports_sixel_graphics_protocol() {
        Renderer::Sixel
    } else {
        Renderer::Unicode
    }
}

fn supports_kitty_graphics_protocol() -> bool {
    let term = std::env::var("TERM").unwrap_or_default();
    let term_program = std::env::var("TERM_PROGRAM").unwrap_or_default();

    let terminals = ["kitty", "WezTerm", "ghostty"];

    terminals
        .iter()
        .any(|t| term.contains(t) || term_program.contains(t))
}

fn supports_sixel_graphics_protocol() -> bool {
    let is_windows_terminal = std::env::var("WT_SESSION").is_ok();
    if is_windows_terminal {
        return true; // Windows Terminal has supported Sixel since version 1.16 
    }

    let term = std::env::var("TERM").unwrap_or_default();
    let term_program = std::env::var("TERM_PROGRAM").unwrap_or_default();

    // Common terminals that support Sixel include xterm, mlterm, and some configurations of mintty
    let terminals = ["mlterm", "WezTerm"];

    terminals
        .iter()
        .any(|t| term.contains(t) || term_program.contains(t))
}

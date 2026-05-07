/// https://sw.kovidgoyal.net/kitty/graphics-protocol/
pub struct KittyRenderer;

impl super::TerminalImageRenderer for KittyRenderer {
    /// https://sw.kovidgoyal.net/kitty/graphics-protocol/
    fn render(&self, img: &image::DynamicImage, width: u16) -> String {
        unimplemented!("Kitty renderer is not implemented yet")
    }
}

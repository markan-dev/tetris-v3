use tetris_core::ui::ColorId;

pub trait MatrixDisplay<const X: usize, const Y: usize = X> {
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]);
}

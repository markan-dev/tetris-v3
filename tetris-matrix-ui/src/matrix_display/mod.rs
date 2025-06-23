use tetris_engine::ui::ColorId;

pub trait MatrixDisplay<const X: usize, const Y: usize> {
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]);
}

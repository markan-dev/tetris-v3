use tetris_core::ui::bitmap::Bitmap;

pub trait MatrixDisplay<const X: usize, const Y: usize> {
    fn draw(&mut self, bitmap: &Bitmap<X, Y>);
}

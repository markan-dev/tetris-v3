use tetris_core::math::Point;
use tetris_core::ui::Rgba;

pub trait MatrixDisplay {
    fn draw(&mut self, position: Point, color: Rgba);
    fn flush(&mut self);
}

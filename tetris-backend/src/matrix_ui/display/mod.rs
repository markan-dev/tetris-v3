use tetris_core::math::Point;
use tetris_core::ui::Color;

pub trait MatrixDisplay {
    fn draw(&mut self, position: Point, color: Color);
    fn flush(&mut self);
}

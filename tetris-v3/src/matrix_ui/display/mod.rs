use crate::math::Point;
use crate::ui::Color;

pub trait MatrixDisplay {
    fn draw(&mut self, position: Point, color: Color);
    fn flush(&mut self);
}

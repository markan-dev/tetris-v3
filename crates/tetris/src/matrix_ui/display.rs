use tetris_core::math::Point;

use crate::matrix_ui::color::Color;

pub trait Display {
    fn draw(&mut self, position: Point, color: Color);
    fn flush(&mut self);
}

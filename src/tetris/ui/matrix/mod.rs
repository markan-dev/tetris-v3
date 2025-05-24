mod r#impl;

pub use r#impl::*;

use super::color::ColorId;

pub trait MatixDisplay<const X: usize, const Y: usize> {
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]);
}

mod console_impl;

pub use console_impl::*;

use super::color::ColorId;

pub trait UiMatrix<const X: usize, const Y: usize> {
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]);
}

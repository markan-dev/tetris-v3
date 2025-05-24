mod console_impl;

pub use console_impl::*;

use super::color::ColorId;
use crate::core::Vector2I;

pub trait UiMatrix<const X: usize, const Y: usize> {
    fn draw(&mut self, pixels: &[Vector2I], color_id: ColorId);
}

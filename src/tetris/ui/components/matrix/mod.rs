use crate::ui::ColorId;

pub mod r#impl;

pub trait MatrixDisplay<const X: usize, const Y: usize> {
    fn draw(&mut self, pixels: &[[ColorId; X]; Y]);
}

use crate::core::Vec2I;
use crate::ui::color::ColorId;

#[derive(Clone)]
pub struct Shape {
    pub pixels: Vec<Vec2I>,
    pub color: ColorId,
}

use crate::core::Vector2I;
use crate::ui::color::ColorId;

#[derive(Clone)]
pub struct Shape {
    pub pixels: Vec<Vector2I>,
    pub color: ColorId,
}

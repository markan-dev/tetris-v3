use crate::Vec2I;
use crate::ui::ColorId;

pub struct InsertTextConfig {
    pub position: Vec2I,
    pub color_id: ColorId,
    pub space_width: usize,
    pub gap: usize,
}

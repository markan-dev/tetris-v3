use super::Sprite;
use crate::ui::color::ColorId;

#[derive(Default, Clone)]
pub struct ColoredSprite {
    pub color_id: ColorId,
    pub sprite: Sprite,
}

impl ColoredSprite {
    #[must_use]
    pub const fn new(color_id: ColorId, sprite: Sprite) -> Self {
        Self { color_id, sprite }
    }
}

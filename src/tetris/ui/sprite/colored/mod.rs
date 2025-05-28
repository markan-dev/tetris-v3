use super::Sprite;
use crate::core::Vec2I;
use crate::prelude::ColorId;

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

    #[must_use]
    pub fn pixels(self) -> Vec<Vec2I> {
        self.sprite.pixels()
    }

    #[must_use]
    pub fn positioned(self, position: Vec2I) -> Self {
        Self {
            sprite: self.sprite.positioned(position),
            ..self
        }
    }
}

use crate::core::Vec2I;
use crate::core::utils::Translate;
use crate::ui::renderer::{Shape, Sprite};

pub trait Position {
    #[must_use]
    fn positioned(self, position: Vec2I) -> Self;
}

impl Position for Sprite {
    fn positioned(self, position: Vec2I) -> Self {
        let pixels = self.pixels.translated(position);
        Self { pixels, ..self }
    }
}

impl Position for Shape {
    fn positioned(self, position: Vec2I) -> Self {
        let pixels = self.pixels.translated(position);
        Self { pixels, ..self }
    }
}

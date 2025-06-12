mod animations;
mod buffer;
mod sprites;

pub use animations::*;
pub use buffer::*;
pub use sprites::*;

use crate::ui::ColorId;
use crate::ui::components::renderer::Sprite;
use crate::ui::options::UiOptions;

pub struct UiState<const X: usize, const Y: usize> {
    pub buffer: UiBuffer<X, Y>,
    pub sprites: UiSprites,
    pub animations: UiAnimations,
}

impl<const X: usize, const Y: usize> UiState<X, Y> {
    #[must_use]
    pub fn new(
        options: &UiOptions,
        bg_sprites: Vec<Sprite>,
        bg_color: ColorId,
    ) -> Self {
        let sprites = UiSprites::new(bg_sprites);
        let mut buffer = UiBuffer::new(bg_color);
        buffer.draw_many(&sprites.bg);
        Self {
            buffer,
            sprites,
            animations: UiAnimations::new(options),
        }
    }
}

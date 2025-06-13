mod animations;
mod buffer;
mod sprites;

pub use animations::*;
pub use buffer::*;
pub use sprites::*;

use crate::constants::{MATRIX_HEIGHT, MATRIX_WIDTH};
use crate::ui::ColorId;
use crate::ui::components::renderer::Sprite;
use crate::ui::options::UiOptions;

pub struct UiState {
    pub buffer: UiBuffer<MATRIX_WIDTH, MATRIX_HEIGHT>,
    pub sprites: UiSprites,
    pub animations: UiAnimations,
}

impl UiState {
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

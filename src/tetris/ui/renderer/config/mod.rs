mod colors;
mod labeled_value;

pub use colors::*;
pub use labeled_value::*;

use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;
use crate::ui::sprite::WrappedArgs;

pub struct SpriteRendererConfig<const BORDERS: usize> {
    pub colors: SpriteRendererColors,
    pub border: [Rectangle; BORDERS],
    pub score: SpriteRendererLabeledValue,
    pub level: SpriteRendererLabeledValue,
    pub blocks_queue: WrappedArgs,
    pub board: Rectangle,
    pub block_display_size: Vec2U,
    pub hold_block_position: Vec2I,
    pub cube_size: u32,
}

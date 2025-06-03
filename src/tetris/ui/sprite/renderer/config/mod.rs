mod colors;

pub use colors::*;

use crate::core::{Vec2I, Vec2U};
use crate::ui::Rectangle;
use crate::ui::sprite::WrappedArgs;

pub struct SpriteRendererConfig<const BORDERS: usize> {
    pub colors: SpriteRendererColorsConfig,
    pub border: [Rectangle; BORDERS],
    pub blocks_queue: WrappedArgs,
    pub score: WrappedArgs,
    pub level: WrappedArgs,
    pub board: Rectangle,
    pub block_display_size: Vec2U,
    pub hold_block_position: Vec2I,
    pub cube_size: u32,
}

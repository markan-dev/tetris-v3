mod colors;
mod labeled_value;
mod letter;
mod modal;

pub use colors::*;
pub use labeled_value::*;
pub use letter::*;
pub use modal::*;

use crate::core::{Vec2I, Vec2U};
use crate::ui::renderer::Rectangle;
use crate::ui::renderer::utils::WrappedArgs;

pub struct SpriteRendererConfig<const BORDERS: usize> {
    pub colors: SpriteRendererColors,
    pub border: [Rectangle; BORDERS],
    pub score: SpriteRendererLabeledValue,
    pub level: SpriteRendererLabeledValue,
    pub modal: SpriteRendererModal,
    pub blocks_queue: WrappedArgs,
    pub board: Rectangle,
    pub block_centered_display: Vec2U,
    pub hold_block_position: Vec2I,
    pub cube_size: u32,
}

mod bar;
mod colors;
mod labeled_value;
mod modal;
mod text;
mod value_format;

pub use bar::*;
pub use colors::*;
pub use labeled_value::*;
pub use modal::*;
pub use text::*;
pub use value_format::*;

use crate::core::{Vec2I, Vec2U};
use crate::ui::components::renderer::Rectangle;

pub struct SpriteRendererConfig<const BORDERS_COUNT: usize> {
    pub colors: SrColorsConfig,
    pub border: [Rectangle; BORDERS_COUNT],
    pub score: SrLabeledValueConfig,
    pub level: SrLabeledValueConfig,
    pub modal: SrModalConfig,
    pub lines_bar: SrBarConfig,
    pub board: Rectangle,
    pub block_centered_display: Vec2U,
    pub blocks_queue_position: Vec2I,
    pub hold_block_position: Vec2I,
    pub cube_size: u8,
}

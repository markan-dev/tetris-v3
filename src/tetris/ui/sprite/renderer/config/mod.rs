mod colors;

pub use colors::*;

use crate::ui::Rectangle;

pub struct SpriteRendererConfig<const BORDERS: usize> {
    pub colors: SpriteRendererColorsConfig,
    pub border: [Rectangle; BORDERS],
    pub cube_size: u32,
    pub hold_block: Rectangle,
    pub board: Rectangle,
}

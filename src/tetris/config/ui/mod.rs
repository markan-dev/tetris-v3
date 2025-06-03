mod background;
mod block;

pub use background::*;
pub use block::*;

use crate::ui::Rectangle;

pub struct UiConfig<const BORDERS: usize> {
    pub bg: UiBackgroundConfig<BORDERS>,
    pub block: UiBlockConfig,
    pub board: Rectangle,
}

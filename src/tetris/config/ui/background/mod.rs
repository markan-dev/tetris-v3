mod border;

pub use border::*;

use crate::ui::color::ColorId;

pub struct UiBackgroundConfig<const BORDERS: usize> {
    pub color: ColorId,
    pub border: UiBorderConfig<BORDERS>,
}

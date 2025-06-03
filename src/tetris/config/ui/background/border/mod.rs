use crate::ui::Rectangle;
use crate::ui::color::ColorId;

pub struct UiBorderConfig<const BORDERS: usize> {
    pub color: ColorId,
    pub rectangles: [Rectangle; BORDERS],
}

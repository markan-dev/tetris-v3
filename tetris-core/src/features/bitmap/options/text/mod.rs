use crate::features::bitmap::options::Location;
use crate::ui::ColorId;

#[derive(Debug, Clone, Copy)]
pub struct TextStyle {
    pub location: Location,
    pub color_id: ColorId,
    pub letter_spacing: usize,
}

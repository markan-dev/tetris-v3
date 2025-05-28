use crate::core::{Vec2I, Vec2U};
use crate::ui::color::ColorId;

pub struct UiBorderConfig<const BORDERS: usize> {
    pub color: ColorId,
    pub shapes: [(Vec2I, Vec2U); BORDERS],
}

use crate::core::Vec2U;
use crate::ui::renderer::Rectangle;
use crate::ui::renderer::config::SrTextConfig;

pub struct SrModalConfig {
    pub message: SrTextConfig,
    pub display: Rectangle,
    pub padding: Vec2U,
    pub border: Vec2U,
}

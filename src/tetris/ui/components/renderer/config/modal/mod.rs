use crate::core::Vec2U;
use crate::ui::components::renderer::Rectangle;
use crate::ui::components::renderer::config::SrTextConfig;

pub struct SrModalConfig {
    pub message: SrTextConfig,
    pub display: Rectangle,
    pub padding: Vec2U,
    pub border: Vec2U,
}

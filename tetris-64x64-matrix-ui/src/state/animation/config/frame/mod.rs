use tetris_core::Vec2U;
use tetris_core::ui::ColorId;

#[derive(Debug, Clone)]
pub struct AnimationFrameConfig {
    pub lines: Vec2U,
    pub lines_bar: Vec2U,
    pub lines_bar_color: ColorId,
}

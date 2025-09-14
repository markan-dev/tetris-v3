use tetris_core::app::game::block::BlockId;
use tetris_core::app::ui::ColorId;

#[derive(Debug, Clone)]
pub struct Theme {
    pub block: fn(BlockId) -> ColorId,
    pub background: ColorId,
    pub foreground: ColorId,
    pub highlight: ColorId,
}

use tetris_core::ColorId;
use tetris_core::block::BlockId;

#[derive(Debug, Clone)]
pub struct Theme {
    pub block: fn(BlockId) -> ColorId,
    pub background: ColorId,
    pub foreground: ColorId,
    pub highlight: ColorId,
}

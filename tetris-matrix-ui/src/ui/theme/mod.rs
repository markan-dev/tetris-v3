use tetris_core::ColorId;
use tetris_core::block::BlockId;

pub struct Theme {
    pub block: fn(BlockId) -> ColorId,
    pub background: ColorId,
    pub foreground: ColorId,
    pub highlight: ColorId,
}

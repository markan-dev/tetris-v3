use tetris_core::Vec2I;

pub struct UiBitmapPositions {
    pub hold_block: Vec2I,
    pub level: Vec2I,
    pub modal: Vec2I,
    pub board: Vec2I,
    pub block_queue: Vec2I,
    pub score: Vec2I,
    pub lines_bar: Vec2I,
    pub lines_bar_mask: Vec2I,
}

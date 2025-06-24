use crate::{BlockBitmap, BoardBitmap};

#[derive(Default)]
pub struct UiCache {
    pub board: BoardBitmap,
    pub falling_block: BlockBitmap,
    pub ghost_block: BlockBitmap,
}

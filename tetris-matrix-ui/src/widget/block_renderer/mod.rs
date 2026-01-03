mod centered;

pub use centered::*;
use tetris_core::features::bitmap::Bitmap;
use tetris_core::game::block::BlockId;

pub trait BlockRenderer<const BMP_X: usize, const BMP_Y: usize> {
    fn render(&self, id: BlockId) -> Bitmap<BMP_X, BMP_Y>;
}

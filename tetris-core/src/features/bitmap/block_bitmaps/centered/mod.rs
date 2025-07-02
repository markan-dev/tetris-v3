use crate::block::BlockId;
use crate::const_for::const_for;
use crate::features::bitmap::Bitmap;
use crate::features::bitmap::block_bitmaps::FilledBlockBitmaps;
use crate::ui::ColorId;

#[derive(Debug)]
pub struct CenteredBlockBitmaps<const X: usize, const Y: usize, const N: usize>
{
    blocks: [Bitmap<X, Y>; N],
}

impl<const X: usize, const Y: usize, const N: usize>
    CenteredBlockBitmaps<X, Y, N>
{
    #[must_use]
    pub const fn new<const FILLED_X: usize, const FILLED_Y: usize>(
        filled_blocks: &FilledBlockBitmaps<FILLED_X, FILLED_Y, N>,
    ) -> Self {
        let mut blocks = [Bitmap::EMPTY; N];
        const_for!(i in 0..N => {
            let bitmap = &filled_blocks.bitmap(BlockId(i), 0).bitmap;
            blocks[i] = Bitmap::filled(ColorId::BLACK).insert_centered(bitmap);
        });
        Self { blocks }
    }

    #[must_use]
    pub const fn bitmap(&self, id: BlockId) -> &Bitmap<X, Y> {
        &self.blocks[id.0]
    }
}

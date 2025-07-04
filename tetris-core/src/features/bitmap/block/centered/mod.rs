use crate::block::BlockId;
use crate::features::bitmap::Bitmap;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::options::Alignment::Center;
use crate::features::bitmap::options::FillType;
use crate::features::bitmap::options::Location::Align;
use crate::range_for;
use crate::ui::ColorId;

#[derive(Debug, Clone)]
pub struct CenteredBlockBitmaps<const X: usize, const Y: usize, const N: usize>
{
    bitmaps: [Bitmap<X, Y>; N],
}

impl<const X: usize, const Y: usize, const N: usize>
    CenteredBlockBitmaps<X, Y, N>
{
    #[must_use]
    pub const fn new<const FILLED_X: usize, const FILLED_Y: usize>(
        filled_blocks: &FilledBlockBitmaps<FILLED_X, FILLED_Y, N>,
    ) -> Self {
        let mut bitmaps = [Bitmap::EMPTY; N];
        range_for!(i in 0..N => {
            let block_bitmap = &filled_blocks.get(BlockId(i), 0).bitmap;
            bitmaps[i].draw(Align(Center), block_bitmap);
            bitmaps[i].fill(FillType::Keep(ColorId::BLACK));
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn bitmap(&self, id: BlockId) -> &Bitmap<X, Y> {
        &self.bitmaps[id.0]
    }
}

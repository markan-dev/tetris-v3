use crate::block::BlockId;
use crate::features::bitmap::Bitmap;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::options::Alignment::Center;
use crate::features::bitmap::options::FillType;
use crate::features::bitmap::options::Location::Align;
use crate::range_for;
use crate::ui::ColorId;

#[derive(Debug, Clone)]
pub struct CenteredBlockBitmaps<
    const BMP_X: usize,
    const BMP_Y: usize,
    const BMP_C: usize,
> {
    bitmaps: [Bitmap<BMP_X, BMP_Y>; BMP_C],
}

impl<const BMP_X: usize, const BMP_Y: usize, const BMP_C: usize>
    CenteredBlockBitmaps<BMP_X, BMP_Y, BMP_C>
{
    #[must_use]
    pub const fn new<const FILLED_S: usize>(
        filled_blocks: &FilledBlockBitmaps<FILLED_S, BMP_C>,
    ) -> Self {
        let mut bitmaps = [Bitmap::EMPTY; BMP_C];
        range_for!(i in 0..BMP_C => {
            let block_bitmap = &filled_blocks.get(BlockId(i), 0).bitmap;
            bitmaps[i] = bitmaps[i]
                .cloned()
                .with(Align(Center), block_bitmap)
                .filled(FillType::Keep(ColorId::BLACK));
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId) -> &Bitmap<BMP_X, BMP_Y> {
        &self.bitmaps[id.0]
    }
}

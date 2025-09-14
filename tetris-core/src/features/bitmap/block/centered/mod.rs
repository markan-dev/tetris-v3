use crate::app::game::block::BlockId;
use crate::app::ui::ColorId;
use crate::features::bitmap::Bitmap;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::options::Alignment::Center;
use crate::features::bitmap::options::FillType;
use crate::features::bitmap::options::Location::Align;
use crate::range_for;

#[derive(Debug, Clone)]
pub struct CenteredBlockBitmaps<const X: usize, const Y: usize, const C: usize>
{
    bitmaps: [Bitmap<X, Y>; C],
}

impl<const X: usize, const Y: usize, const C: usize>
    CenteredBlockBitmaps<X, Y, C>
{
    #[must_use]
    pub const fn new<const FILLED_BMP_S: usize>(
        filled_blocks: &FilledBlockBitmaps<FILLED_BMP_S, C>,
    ) -> Self {
        let mut bitmaps = [Bitmap::EMPTY; _];
        range_for!(i in 0..C => {
            let block_bitmap = &filled_blocks.get(BlockId(i), 0).bitmap;
            bitmaps[i] = bitmaps[i]
                .cloned()
                .with(Align(Center), block_bitmap)
                .filled(FillType::Keep(ColorId::BLACK));
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId) -> &Bitmap<X, Y> {
        &self.bitmaps[id.0]
    }
}

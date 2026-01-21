use crate::block::BlockId;
use crate::const_for;
use crate::ui::Rgba;
use crate::ui::bitmap::Bitmap;
use crate::ui::bitmap::options::Location::Align;
use crate::ui::bitmap::options::{Alignment, FillType};
use crate::ui::block_bitmaps::FilledBlockBitmaps;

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
        const_for!(i in 0..C => {
            let (bitmap, _) = &filled_blocks.get(BlockId(i), 0);
            bitmaps[i]
                .draw_bitmap(Align(Alignment::Center), bitmap)
                .fill(FillType::Background, Rgba::BLACK);
        });
        Self { bitmaps }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId) -> &Bitmap<X, Y> {
        &self.bitmaps[id.0]
    }
}

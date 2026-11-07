use crate::arrayvec::ArrayVec;
use crate::core::block::BlockId;
use crate::core::math::{Point, Rect, Translate};
use crate::matrix_ui::bitmap::layout::{Alignment, Layout};
use crate::matrix_ui::bitmap::{Bitmap, BlockBitmaps, FilledBlockBitmaps};
use crate::matrix_ui::widget::stateless::StatelessWidget;

pub struct CenteredBlocksWidget<
    'a,
    S,
    const BLOCK_QUEUE_L: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    frame: Rect,
    get_blocks: fn(&S) -> ArrayVec<BlockId, BLOCK_QUEUE_L>,
    bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
}

impl<'a, S, const BLOCK_QUEUE_L: usize, const BMP_S: usize, const BMP_C: usize>
    CenteredBlocksWidget<'a, S, BLOCK_QUEUE_L, BMP_S, BMP_C>
{
    #[must_use]
    pub const fn new(
        get_blocks: fn(&S) -> ArrayVec<BlockId, BLOCK_QUEUE_L>,
        frame: Rect,
        bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        Self {
            frame,
            get_blocks,
            bitmaps,
        }
    }
}

impl<
    S,
    const BLOCK_QUEUE_L: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for CenteredBlocksWidget<'_, S, BLOCK_QUEUE_L, BMP_S, BMP_C>
{
    type GameState = S;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        for (i, id) in (self.get_blocks)(state).iter().enumerate() {
            let (block_bmp, _) = self.bitmaps.get(*id, 0);
            let y_offset = (i * self.frame.size.height) as i32;
            let frame = self.frame.translated(Point::new(0, y_offset));
            let layout = Layout::new(Alignment::center(), Some(frame));
            display.draw_bitmap(layout, block_bmp);
        }
    }
}

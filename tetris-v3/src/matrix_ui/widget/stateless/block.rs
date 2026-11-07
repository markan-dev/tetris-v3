use crate::core::block::Block;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::bitmap::{Bitmap, BlockBitmaps};
use crate::matrix_ui::widget::stateless::{BoardConfig, StatelessWidget};

pub struct BlockWidget<'a, S, const BMP_S: usize> {
    get_block: fn(&S) -> Block,
    board_cfg: &'a BoardConfig,
    bitmaps: &'a dyn BlockBitmaps<BMP_S>,
}

impl<'a, S, const BMP_S: usize> BlockWidget<'a, S, BMP_S> {
    #[must_use]
    pub const fn new(
        get_block: fn(&S) -> Block,
        board_cfg: &'a BoardConfig,
        bitmaps: &'a dyn BlockBitmaps<BMP_S>,
    ) -> Self {
        Self {
            get_block,
            board_cfg,
            bitmaps,
        }
    }
}

impl<S, const BMP_S: usize, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatelessWidget<DISPLAY_X, DISPLAY_Y> for BlockWidget<'_, S, BMP_S>
{
    type GameState = S;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        let block = (self.get_block)(state);
        let bitmap_pos = self.board_cfg.position
            + block.position.scaled(self.board_cfg.cube_size);
        let (bitmap, offset) = self.bitmaps.get(block.id, block.rotation);
        let position = bitmap_pos + offset;
        display.draw_bitmap(Layout::at(position), bitmap);
    }
}

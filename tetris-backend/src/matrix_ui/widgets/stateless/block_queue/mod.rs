use tetris_core::math::Rect;
use tetris_core::ui::bitmap::{Alignment, Bitmap, Location};
use tetris_core::ui::block_bitmaps::FilledBlockBitmaps;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateless::StatelessWidget;

pub struct BlockQueueWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    frame: Rect,
    bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
>
    BlockQueueWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
        BMP_C,
    >
{
    #[must_use]
    pub const fn new(
        frame: Rect,
        bitmaps: &'a FilledBlockBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        Self { frame, bitmaps }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BlockQueueWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
        BMP_C,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(
        &self,
        state: &Self::GameState,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) {
        let mut position = self.frame.origin;
        for id in state.block_queue {
            let (block_bmp, _) = self.bitmaps.get(id, 0);
            let centered = Location::Align(Alignment::Center);
            let block_pos = position
                + centered.position(self.frame.size, block_bmp.content().size);
            display.draw_bitmap(Location::At(block_pos), block_bmp);
            position.y += self.frame.size.height as i32;
        }
    }
}

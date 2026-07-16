use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::BlockId;
use tetris_core::math::{Point, Rect, Translate};
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::{Alignment, AlignmentAxis, Layout};
use tetris_core::ui::block_bitmaps::{BlockBitmaps, FilledBlockBitmaps};

use crate::game::GameState;
use crate::matrix_ui::widgets::stateless::StatelessWidget;

pub struct CenteredBlocksWidget<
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
    get_blocks: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> ArrayVec<BlockId, BLOCK_QUEUE_L>,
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
    CenteredBlocksWidget<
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
        get_blocks: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> ArrayVec<BlockId, BLOCK_QUEUE_L>,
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
    for CenteredBlocksWidget<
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
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        for (i, id) in (self.get_blocks)(state).iter().enumerate() {
            let (block_bmp, _) = self.bitmaps.get(*id, 0);
            let y_offset = (i * self.frame.size.height) as i32;
            let frame = self.frame.translated(Point::y(y_offset));
            let layout = Layout {
                alignment: Alignment::align(AlignmentAxis::Center),
                container: Some(frame),
            };
            display.draw_bitmap(layout, block_bmp);
        }
    }
}

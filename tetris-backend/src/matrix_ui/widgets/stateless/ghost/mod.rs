use tetris_core::math::Point;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::block_bitmaps::BlockOutlineBitmaps;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateless::StatelessWidget;

pub struct GhostWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
    const BMP_C: usize,
> {
    board_pos: Point,
    cube_size: usize,
    bitmaps: &'a BlockOutlineBitmaps<BMP_S, BMP_C>,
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
    GhostWidget<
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
        board_pos: Point,
        cube_size: usize,
        bitmaps: &'a BlockOutlineBitmaps<BMP_S, BMP_C>,
    ) -> Self {
        Self {
            board_pos,
            cube_size,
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
    for GhostWidget<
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
        let (bitmap, offset) =
            self.bitmaps.get(state.block.id, state.block.rotation);
        let block_pos =
            state.block.position + Point::new(0, state.drop_distance);
        let bitmap_pos =
            self.board_pos + block_pos.scaled(self.cube_size) + offset;
        display.draw_bitmap(Layout::fixed(bitmap_pos), bitmap);
    }
}

use tetris_core::math::Point;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::layout::Layout;
use tetris_core::ui::block_bitmaps::BlockBitmaps;

use crate::game::GameState;
use crate::matrix_ui::widgets::stateless::{BoardConfig, StatelessWidget};

pub struct BlockWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
> {
    get_position: fn(
        &GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
    ) -> Point,
    board_cfg: &'a BoardConfig,
    bitmaps: &'a dyn BlockBitmaps<BMP_S>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_S: usize,
>
    BlockWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
    >
{
    #[must_use]
    pub const fn new(
        get_position: fn(
            &GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
        ) -> Point,
        board_cfg: &'a BoardConfig,
        bitmaps: &'a dyn BlockBitmaps<BMP_S>,
    ) -> Self {
        Self {
            get_position,
            board_cfg,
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
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BlockWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_S,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    ) {
        let block_pos = (self.get_position)(state);
        let bitmap_pos = self.board_cfg.position
            + block_pos.scaled(self.board_cfg.cube_size);
        let (bitmap, offset) =
            self.bitmaps.get(state.block.id, state.block.rotation);
        let position = bitmap_pos + offset;
        display.draw_bitmap(Layout::fixed(position), bitmap);
    }
}

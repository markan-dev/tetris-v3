use tetris_core::game::GameEvent;
use tetris_core::math::Point;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::options::Location;
use tetris_core::ui::block_bitmaps::CenteredBlockBitmaps;

use crate::game::GameState;
use crate::ui::widgets::stateless::StatelessWidget;

pub struct BlockQueueWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_X: usize,
    const BMP_Y: usize,
    const BMP_C: usize,
> {
    position: Point,
    bitmaps: &'a CenteredBlockBitmaps<BMP_X, BMP_Y, BMP_C>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_X: usize,
    const BMP_Y: usize,
    const BMP_C: usize,
>
    BlockQueueWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        BMP_X,
        BMP_Y,
        BMP_C,
    >
{
    #[must_use]
    pub const fn new(
        position: Point,
        bitmaps: &'a CenteredBlockBitmaps<BMP_X, BMP_Y, BMP_C>,
    ) -> Self {
        Self { position, bitmaps }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const BMP_X: usize,
    const BMP_Y: usize,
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
        BMP_X,
        BMP_Y,
        BMP_C,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn should_render(
        &self,
        events: &tetris_core::enumset::EnumSet<GameEvent>,
    ) -> bool {
        !events
            .is_disjoint(GameEvent::GeneratedBlock | GameEvent::StatusChanged)
    }

    fn render(
        &self,
        state: &Self::GameState,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) {
        let mut position = self.position;
        for id in state.block_queue {
            let block_bmp = self.bitmaps.get(id);
            display.draw_bitmap(Location::At(position), block_bmp);
            position.y += BMP_Y as i32;
        }
    }
}

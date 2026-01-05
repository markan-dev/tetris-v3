use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::features::bitmap::block::CenteredBlockBitmaps;
use tetris_core::game::GameEvent;
use tetris_core::game::state::GameState;
use tetris_core::math::Vec2I;

use crate::widget::stateless::StatelessWidget;

pub struct BlockQueueWidget<
    'a,
    const BMP_X: usize,
    const BMP_Y: usize,
    const BMP_C: usize,
> {
    position: Vec2I,
    bitmaps: &'a CenteredBlockBitmaps<BMP_X, BMP_Y, BMP_C>,
}

impl<'a, const BMP_X: usize, const BMP_Y: usize, const BMP_C: usize>
    BlockQueueWidget<'a, BMP_X, BMP_Y, BMP_C>
{
    #[must_use]
    pub const fn new(
        position: Vec2I,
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
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BMP_X: usize,
    const BMP_Y: usize,
>
    StatelessWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BlockQueueWidget<'_, BMP_X, BMP_Y, BLOCK_C>
{
    fn should_render(
        &self,
        events: &tetris_core::enumset::EnumSet<GameEvent>,
    ) -> bool {
        !events
            .is_disjoint(GameEvent::GeneratedBlock | GameEvent::StatusChanged)
    }

    fn render(
        &self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        let mut position = self.position;
        for id in state.block_queue {
            let bitmap = self.bitmaps.get(id);
            buf.draw(bitmap, position);
            position.y += BMP_Y as i16;
        }
    }
}

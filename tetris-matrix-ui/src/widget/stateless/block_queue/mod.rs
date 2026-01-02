use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::game::GameEvent;
use tetris_core::game::block::BlockPoints;
use tetris_core::game::state::GameState;
use tetris_core::math::Vec2I;
use tetris_core::ui::ColorId;

use crate::widget::stateless::StatelessWidget;

pub struct BlockQueueWidget<'a, const CUBE_C: usize, const BLOCK_C: usize> {
    block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
    block_colors: &'a [ColorId; BLOCK_C],
    position: Vec2I,
}

impl<'a, const CUBE_C: usize, const BLOCK_C: usize>
    BlockQueueWidget<'a, CUBE_C, BLOCK_C>
{
    #[must_use]
    pub const fn new(
        block_points: &'a BlockPoints<CUBE_C, BLOCK_C>,
        block_colors: &'a [ColorId; BLOCK_C],
        position: Vec2I,
    ) -> Self {
        Self {
            block_points,
            block_colors,
            position,
        }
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
>
    StatelessWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    > for BlockQueueWidget<'_, BLOCK_CUBE_C, BLOCK_C>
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
        _buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        for _id in state.block_queue {}
    }
}

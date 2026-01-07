use tetris_core::features::ui::DisplayBuf;
use tetris_core::features::ui::bitmap::Bitmap;
use tetris_core::game::GameEvent;
use tetris_core::game::state::GameState;
use tetris_core::math::Vec2I;

use crate::widget::stateless::StatelessWidget;

pub struct BackgroundWidget<'a, const DISPLAY_X: usize, const DISPLAY_Y: usize>
{
    border_bitmap: &'a Bitmap<DISPLAY_X, DISPLAY_Y>,
}

impl<'a, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    BackgroundWidget<'a, DISPLAY_X, DISPLAY_Y>
{
    #[must_use]
    pub const fn new(border_bitmap: &'a Bitmap<DISPLAY_X, DISPLAY_Y>) -> Self {
        Self { border_bitmap }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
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
    > for BackgroundWidget<'_, DISPLAY_X, DISPLAY_Y>
{
    fn should_render(
        &self,
        events: &tetris_core::enumset::EnumSet<GameEvent>,
    ) -> bool {
        events.contains(GameEvent::StatusChanged)
    }

    fn render(
        &self,
        _state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        buf: &mut DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    ) {
        buf.draw(self.border_bitmap, Vec2I::ZERO);
    }
}

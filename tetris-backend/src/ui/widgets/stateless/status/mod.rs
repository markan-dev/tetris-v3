use tetris_core::game::GameEvent;
use tetris_core::ui::bitmap::Bitmap;
use tetris_core::ui::bitmap::options::Location;

use crate::game::{GameState, GameStatus};
use crate::ui::widgets::stateless::StatelessWidget;

pub struct StatusWidget<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    modals: fn(GameStatus) -> &'a Bitmap<DISPLAY_X, DISPLAY_Y>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    StatusWidget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    #[must_use]
    pub const fn new(
        modals: fn(GameStatus) -> &'a Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self { modals }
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
> StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for StatusWidget<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn should_render(
        &self,
        events: &tetris_core::enumset::EnumSet<GameEvent>,
    ) -> bool {
        events.contains(GameEvent::StatusChanged)
    }

    fn render(
        &self,
        state: &Self::GameState,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
    ) {
        let status_bmp = (self.modals)(state.status);
        let location = Location::At(status_bmp.content().position);
        display.draw_bitmap(location, status_bmp);
    }
}

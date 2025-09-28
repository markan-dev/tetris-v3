use core::time::Duration;

extern crate std;

use tetris_core::app::game::state::{GameState, GameStateEvent};
use tetris_core::app::ui::{ColorId, Ui};
use tetris_core::enumset::EnumSet;

use crate::MatrixDisplay;
use crate::ui::UiConfig;

pub struct MatrixUiImpl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    buf: [[ColorId; DISPLAY_X]; DISPLAY_Y],
    config: &'a UiConfig,
    matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    MatrixUiImpl<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig,
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            buf: [[ColorId::BLACK; _]; _],
            config,
            matrix_display,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    fn render(
        &mut self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        state_change_events: EnumSet<GameStateEvent>,
        delta: Duration,
    ) {
        let mut changed = false;
        if changed {
            self.matrix_display.draw(&self.buf);
        }
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}

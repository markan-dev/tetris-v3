use core::time::Duration;

use tetris_core::ColorId;
use tetris_core::game::GameState;
use tetris_core::ui::Ui;

use crate::{MatrixDisplay, Widget};

pub struct MatrixUiImpl<
    'a,
    'b,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    buf: [[ColorId; DISPLAY_X]; DISPLAY_Y],
    widgets: &'a [Widget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >],
    matrix_display: &'b mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
}

impl<
    'a,
    'b,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    MatrixUiImpl<
        'a,
        'b,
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
        widgets: &'a [Widget<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >],
        matrix_display: &'b mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            buf: [[ColorId::BLACK; _]; _],
            widgets,
            matrix_display,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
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
        state: &GameState<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, MAX_POINTS_C>,
        delta: Duration,
    ) {
        let mut changed = false;
        for widget in self.widgets {
            if (widget.trigger)(state) {
                (widget.render)(&mut self.buf, state, delta);
                changed = true;
            }
        }
        if changed {
            self.matrix_display.draw(&self.buf);
        }
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}

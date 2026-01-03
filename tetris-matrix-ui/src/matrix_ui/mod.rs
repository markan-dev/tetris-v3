use core::time::Duration;

use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;
use tetris_core::game::GameEvent;
use tetris_core::game::state::GameState;
use tetris_core::ui::Ui;

use crate::MatrixDisplay;
use crate::widget::Widget;

pub struct MatrixUiImpl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
> {
    display_buf: DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    widgets: [Widget<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >; WIDGET_C],
    matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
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
    const WIDGET_C: usize,
>
    MatrixUiImpl<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
    >
{
    #[must_use]
    pub fn new(
        widgets: [Widget<
            'a,
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >; WIDGET_C],
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            display_buf: DisplayBuf::new(),
            widgets,
            matrix_display,
        }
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
    const WIDGET_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
    >
{
    fn render(
        &mut self,
        state: &GameState<
            BOARD_X,
            BOARD_Y,
            BLOCK_CUBE_C,
            BLOCK_QUEUE_L,
            MAX_POINTS_C,
        >,
        events: &EnumSet<GameEvent>,
        delta: Duration,
    ) {
        let display_buf = &mut self.display_buf;
        for widget in &mut self.widgets {
            match widget {
                Widget::Stateless(widget) => {
                    if widget.should_render(events) {
                        widget.render(state, display_buf);
                    }
                }
                Widget::Stateful(widget) => {
                    if widget.should_render(events) {
                        widget.render(state, events, delta, display_buf);
                    }
                }
            }
        }
        if self.display_buf.changed() {
            self.matrix_display.draw(self.display_buf.buf());
        }
    }

    fn blocking_animation(&self) -> bool {
        false
    }
}

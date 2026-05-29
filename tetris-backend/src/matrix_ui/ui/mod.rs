use core::time::Duration;

use tetris_core::enumset::EnumSet;
use tetris_core::game::GameEvent;
use tetris_core::ui::Ui;
use tetris_core::ui::bitmap::Bitmap;

use crate::game::GameState;
use crate::matrix_ui::MatrixDisplay;
use crate::matrix_ui::widgets::Widget;

pub struct MatrixUiImpl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_QUEUE_L: usize,
    const MAX_POINTS_C: usize,
    const WIDGET_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    bitmap: Bitmap<DISPLAY_X, DISPLAY_Y>,
    changed: bool,
    widgets: [Widget<
        'a,
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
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
    const WIDGET_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
>
    MatrixUiImpl<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        WIDGET_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    #[must_use]
    pub fn new(
        widgets: [Widget<
            'a,
            GameState<
                BOARD_X,
                BOARD_Y,
                BLOCK_CUBE_C,
                BLOCK_QUEUE_L,
                MAX_POINTS_C,
            >,
            DISPLAY_X,
            DISPLAY_Y,
        >; WIDGET_C],
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            bitmap: Bitmap::new(),
            changed: true,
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
    const WIDGET_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_CUBE_C,
        BLOCK_QUEUE_L,
        MAX_POINTS_C,
        WIDGET_C,
        DISPLAY_X,
        DISPLAY_Y,
    >
{
    type GameState =
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>;

    fn render(
        &mut self,
        state: &Self::GameState,
        events: &EnumSet<GameEvent>,
        delta: Duration,
    ) {
        for widget in &mut self.widgets {
            match widget {
                Widget::Stateless(widget) => {
                    if widget.should_render(events) {
                        widget.render(state, &mut self.bitmap);
                        self.changed = true;
                    }
                }
                Widget::Stateful(widget) => {
                    if widget.should_render(events) {
                        widget.render(state, events, delta, &mut self.bitmap);
                        self.changed = true;
                    }
                }
            }
        }
        if self.changed {
            self.matrix_display.draw(&self.bitmap);
            self.changed = false;
        }
    }

    fn blocking_animation(&self) -> bool {
        false
    }
}

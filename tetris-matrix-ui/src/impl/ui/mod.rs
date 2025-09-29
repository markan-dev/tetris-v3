use core::time::Duration;

extern crate std;

use tetris_core::app::game::state::{GameState, GameStateEvent};
use tetris_core::app::ui::{ColorId, Ui};
use tetris_core::enumset::EnumSet;

use crate::MatrixDisplay;
use crate::stateful_widget::StatefulWidget;
use crate::ui::UiConfig;
use crate::widget::Widget;

pub struct MatrixUiImpl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
    const STATEFUL_WIDGET_C: usize,
> {
    buf: [[ColorId; DISPLAY_X]; DISPLAY_Y],
    config: &'a UiConfig,
    widgets: [&'a dyn Widget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >; WIDGET_C],
    stateful_widgets: [&'a mut dyn StatefulWidget<
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
    >; STATEFUL_WIDGET_C],
    matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
    const STATEFUL_WIDGET_C: usize,
>
    MatrixUiImpl<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
        STATEFUL_WIDGET_C,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig,
        widgets: [&'a dyn Widget<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >; WIDGET_C],
        stateful_widgets: [&'a mut dyn StatefulWidget<
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >; STATEFUL_WIDGET_C],
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            buf: [[ColorId::BLACK; _]; _],
            config,
            widgets,
            stateful_widgets,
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
    const WIDGET_C: usize,
    const STATEFUL_WIDGET_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
        STATEFUL_WIDGET_C,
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
        events: &EnumSet<GameStateEvent>,
        delta: Duration,
    ) {
        let mut changed = false;
        for widget in self.widgets {
            if widget.should_render(events) {
                widget.render(self.config, &mut self.buf, state, delta);
                changed = true;
            }
        }
        for widget in &mut self.stateful_widgets {
            if widget.should_render(events) {
                widget.render(self.config, &mut self.buf, state, delta);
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

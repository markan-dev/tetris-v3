use core::time::Duration;

use tetris_core::app::game::GameEvent;
use tetris_core::app::game::state::GameState;
use tetris_core::app::ui::Ui;
use tetris_core::enumset::EnumSet;
use tetris_core::features::bitmap::DisplayBuf;

use crate::MatrixDisplay;
use crate::ui::config::UiConfig;
use crate::widget::Widget;

pub struct MatrixUiImpl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
> {
    display_buf: DisplayBuf<DISPLAY_X, DISPLAY_Y>,
    config: &'a UiConfig<'a, BLOCK_C>,
    widgets: [(
        GameEvent,
        Widget<
            'a,
            BOARD_X,
            BOARD_Y,
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            BLOCK_C,
            MAX_POINTS_C,
            DISPLAY_X,
            DISPLAY_Y,
        >,
    ); WIDGET_C],
    matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
}

impl<
    'a,
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
>
    MatrixUiImpl<
        'a,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        BLOCK_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
    >
{
    #[must_use]
    pub fn new(
        config: &'a UiConfig<BLOCK_C>,
        widgets: [(
            GameEvent,
            Widget<
                'a,
                BOARD_X,
                BOARD_Y,
                BLOCK_QUEUE_L,
                BLOCK_CUBE_C,
                BLOCK_C,
                MAX_POINTS_C,
                DISPLAY_X,
                DISPLAY_Y,
            >,
        ); WIDGET_C],
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self {
            display_buf: DisplayBuf::default(),
            config,
            widgets,
            matrix_display,
        }
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
> Ui<BOARD_X, BOARD_Y, BLOCK_QUEUE_L, BLOCK_CUBE_C, MAX_POINTS_C>
    for MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        BLOCK_C,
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
            BLOCK_QUEUE_L,
            BLOCK_CUBE_C,
            MAX_POINTS_C,
        >,
        events: &EnumSet<GameEvent>,
        delta: Duration,
    ) {
        for (event, widget) in &mut self.widgets {
            if events.contains(*event) {
                let display_buf = &mut self.display_buf;
                match widget {
                    Widget::Stateless(widget) => {
                        widget(self.config, state, display_buf);
                    }
                    Widget::Stateful(stateful_widget) => {
                        stateful_widget(self.config, state, delta, display_buf);
                    }
                }
            }
        }
        if self.display_buf.changed() {
            self.matrix_display.draw(self.display_buf.buf());
        }
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}

impl<
    const BOARD_X: usize,
    const BOARD_Y: usize,
    const BLOCK_QUEUE_L: usize,
    const BLOCK_CUBE_C: usize,
    const BLOCK_C: usize,
    const MAX_POINTS_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const WIDGET_C: usize,
>
    MatrixUiImpl<
        '_,
        BOARD_X,
        BOARD_Y,
        BLOCK_QUEUE_L,
        BLOCK_CUBE_C,
        BLOCK_C,
        MAX_POINTS_C,
        DISPLAY_X,
        DISPLAY_Y,
        WIDGET_C,
    >
{
}

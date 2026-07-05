use core::time::Duration;

use tetris_core::math::Point;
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
    widgets: [Widget<
        'a,
        GameState<BOARD_X, BOARD_Y, BLOCK_CUBE_C, BLOCK_QUEUE_L, MAX_POINTS_C>,
        DISPLAY_X,
        DISPLAY_Y,
    >; WIDGET_C],
    display: &'a mut dyn MatrixDisplay,
    buf: Bitmap<DISPLAY_X, DISPLAY_Y>,
    blocking_animation: bool,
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
        display: &'a mut dyn MatrixDisplay,
    ) -> Self {
        Self {
            widgets,
            display,
            buf: Bitmap::new(),
            blocking_animation: false,
        }
    }

    fn display(&mut self, buf: &Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let mut changed = false;
        for y in 0..DISPLAY_Y {
            for x in 0..DISPLAY_X {
                let position = Point::new(x as i32, y as i32);
                let color = buf[position];
                if color != self.buf[position] {
                    if self.blocking_animation {
                        self.display.draw(position, color);
                    } else {
                        self.display.draw(position, color);
                        self.buf[position] = color;
                    }
                    changed = true;
                }
            }
        }
        if changed {
            self.display.flush();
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

    fn render(&mut self, state: &Self::GameState, delta: Duration) {
        self.blocking_animation = false;
        let mut buf = Bitmap::new();

        for widget in &mut self.widgets {
            match widget {
                Widget::Stateless(widget) => {
                    widget.render(&mut buf, state);
                }
                Widget::Stateful(widget) => {
                    if widget.render(&mut buf, state, delta) {
                        self.blocking_animation = true;
                        self.buf = Bitmap::new();
                        break;
                    }
                }
            }
        }
        self.display(&buf);
    }

    fn blocking_animation(&self) -> bool {
        self.blocking_animation
    }
}

pub mod bitmap;
pub mod color;
pub mod font;
pub mod macros;
pub mod widget;

mod display;

use core::time::Duration;

pub use display::*;

use crate::backend::game::GameState;
use crate::math::Point;
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::widget::Widget;
use crate::ui::Ui;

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
        }
    }

    fn render_buf(&mut self, buf: &Bitmap<DISPLAY_X, DISPLAY_Y>) {
        let mut changed = false;
        for y in 0..DISPLAY_Y {
            for x in 0..DISPLAY_X {
                let position = Point::new(x as i32, y as i32);
                let color = buf[position];
                if color != self.buf[position] {
                    self.display.draw(position, color.unwrap_or_default());
                    self.buf[position] = color;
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

    fn render(&mut self, state: &Self::GameState, delta: Duration) -> bool {
        let mut locked = false;
        let mut buf = Bitmap::new();

        for widget in &mut self.widgets {
            match widget {
                Widget::Stateless(widget) => {
                    widget.render(&mut buf, state);
                }
                Widget::Stateful(widget) => {
                    if widget.update(state, delta) {
                        locked = true;
                    }
                    widget.render(&mut buf);
                }
            }
        }
        self.render_buf(&buf);
        locked
    }
}

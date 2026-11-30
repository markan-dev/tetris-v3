use core::time::Duration;

use tetris_core::Ui;
use tetris_core::math::Point;
use crate::matrix_ui::MatrixDisplay;
use crate::bitmap::Bitmap;
use crate::widget::Widget;

pub struct MatrixUi<
    'a,
    'b,
    S,
    const WIDGET_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    widgets: [Widget<'a, S, DISPLAY_X, DISPLAY_Y>; WIDGET_C],
    display: &'b mut dyn MatrixDisplay,
}

impl<
    'a,
    'b,
    S,
    const WIDGET_C: usize,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> MatrixUi<'a, 'b, S, WIDGET_C, DISPLAY_X, DISPLAY_Y>
{
    #[must_use]
    pub fn new(
        widgets: [Widget<'a, S, DISPLAY_X, DISPLAY_Y>; WIDGET_C],
        display: &'b mut dyn MatrixDisplay,
    ) -> Self {
        Self { widgets, display }
    }
}

impl<S, const WIDGET_C: usize, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    Ui for MatrixUi<'_, '_, S, WIDGET_C, DISPLAY_X, DISPLAY_Y>
{
    type GameState = S;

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
        for y in 0..DISPLAY_Y {
            for x in 0..DISPLAY_X {
                let position = Point::new(x as i32, y as i32);
                let color = buf[position];
                self.display.draw(position, color.unwrap_or_default());
            }
        }
        self.display.flush();
        locked
    }
}

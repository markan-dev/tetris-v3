use core::marker::PhantomData;

use crate::core::math::Point;
use crate::matrix_ui::bitmap::Bitmap;
use crate::matrix_ui::bitmap::layout::Layout;
use crate::matrix_ui::widget::stateless::StatelessWidget;

pub struct BackgroundWidget<
    'a,
    S,
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
> {
    bg: &'a Bitmap<DISPLAY_X, DISPLAY_Y>,
    phantom: PhantomData<S>,
}

impl<'a, S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    BackgroundWidget<'a, S, DISPLAY_X, DISPLAY_Y>
{
    #[must_use]
    pub const fn new(bg: &'a Bitmap<DISPLAY_X, DISPLAY_Y>) -> Self {
        Self {
            bg,
            phantom: PhantomData,
        }
    }
}

impl<S, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    StatelessWidget<DISPLAY_X, DISPLAY_Y>
    for BackgroundWidget<'_, S, DISPLAY_X, DISPLAY_Y>
{
    type GameState = S;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        _state: &Self::GameState,
    ) {
        display.draw_bitmap(Layout::at(Point::ZERO), self.bg);
    }
}

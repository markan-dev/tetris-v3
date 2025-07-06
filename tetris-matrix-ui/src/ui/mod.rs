use core::time::Duration;

use tetris_core::game::GameState2;
use tetris_core::ui::Ui;

use crate::MatrixDisplay;

pub struct MatrixUiImpl<'a, const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
}

impl<'a, const DISPLAY_X: usize, const DISPLAY_Y: usize>
    MatrixUiImpl<'a, DISPLAY_X, DISPLAY_Y>
{
    #[must_use]
    pub fn new(
        matrix_display: &'a mut dyn MatrixDisplay<DISPLAY_X, DISPLAY_Y>,
    ) -> Self {
        Self { matrix_display }
    }
}

impl<const DISPLAY_X: usize, const DISPLAY_Y: usize> Ui
    for MatrixUiImpl<'_, DISPLAY_X, DISPLAY_Y>
{
    fn render(&mut self, state: &GameState2, delta: Duration) {
        todo!()
    }

    fn lines_anim_active(&self) -> bool {
        todo!()
    }
}

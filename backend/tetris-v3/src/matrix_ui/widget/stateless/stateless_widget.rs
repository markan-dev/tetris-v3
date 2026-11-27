use crate::matrix_ui::bitmap::Bitmap;

pub trait StatelessWidget<const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    type GameState;

    fn render(
        &self,
        display: &mut Bitmap<DISPLAY_X, DISPLAY_Y>,
        state: &Self::GameState,
    );
}

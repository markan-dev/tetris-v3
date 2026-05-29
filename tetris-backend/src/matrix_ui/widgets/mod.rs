use crate::matrix_ui::widgets::stateful::StatefulWidget;
use crate::matrix_ui::widgets::stateless::StatelessWidget;

pub mod stateful;
pub mod stateless;

pub enum Widget<'a, GameState, const DISPLAY_X: usize, const DISPLAY_Y: usize> {
    Stateless(
        &'a dyn StatelessWidget<DISPLAY_X, DISPLAY_Y, GameState = GameState>,
    ),
    Stateful(
        &'a mut dyn StatefulWidget<DISPLAY_X, DISPLAY_Y, GameState = GameState>,
    ),
}

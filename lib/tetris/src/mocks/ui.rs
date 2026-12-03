use core::marker::PhantomData;
use core::time::Duration;

use tetris_core::Ui;

#[derive(Debug, Clone)]
pub struct UiMock<S> {
    phantom: PhantomData<S>,
}

impl<S> UiMock<S> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            phantom: PhantomData,
        }
    }
}

impl<S> Default for UiMock<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> Ui for UiMock<S> {
    type GameState = S;

    fn render(&mut self, _state: &Self::GameState, _delta: Duration) -> bool {
        false
    }
}

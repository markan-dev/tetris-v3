use core::marker::PhantomData;
use core::time::Duration;

use crate::core::Ui;

#[derive(Debug, Clone)]
pub struct UiMock<S> {
    phantom: PhantomData<S>,
}

impl<S> UiMock<S> {
    pub fn new() -> Self {
        Self {
            phantom: PhantomData,
        }
    }
}

impl<S> Ui for UiMock<S> {
    type GameState = S;

    fn render(&mut self, _state: &Self::GameState, _delta: Duration) -> bool {
        false
    }
}

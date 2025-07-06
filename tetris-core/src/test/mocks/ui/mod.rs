use std::time::Duration;

use crate::game::GameState2;
use crate::ui::Ui;

#[derive(Debug, Clone)]
pub struct UiMock;

impl UiMock {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Ui for UiMock {
    fn render(&mut self, _state: &GameState2, _delta: Duration) {
        todo!()
    }

    fn lines_anim_active(&self) -> bool {
        false
    }
}

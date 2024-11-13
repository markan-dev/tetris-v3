use std::slice::Iter;

use super::{Action, Controller};

pub struct ControllerMock {
    action: Option<Action>,
}

impl ControllerMock {
    pub fn new() -> Self {
        Self { action: None }
    }

    pub fn simulate_action_press(&mut self, action: Action) {
        self.action = Some(action);
    }

    pub fn release(&mut self) {
        self.action = None;
    }
}

impl Controller for ControllerMock {
    fn get_input_action(&self) -> Option<Action> {
        self.action
    }
}

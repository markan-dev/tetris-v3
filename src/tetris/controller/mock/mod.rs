use super::{Action, Controller};

pub struct ControllerMock {}

impl ControllerMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl Controller for ControllerMock {}

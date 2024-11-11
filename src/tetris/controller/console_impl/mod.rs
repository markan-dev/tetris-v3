use super::{Action, Controller};

pub struct ConsoleControllerImpl {}

impl ConsoleControllerImpl {
    pub fn new() -> Self {
        Self {}
    }
}

impl Controller for ConsoleControllerImpl {
    fn get_input_actions(&mut self) -> Vec<Action> {
        todo!()
    }
}

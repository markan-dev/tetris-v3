use super::{Action, Controller};

pub struct ControllerMock {
    actions: Vec<Action>,
}

impl ControllerMock {
    pub fn new() -> Self {
        ControllerMock { actions: vec![] }
    }

    pub fn emulate_action(&mut self, action: Action) {
        self.actions.push(action);
    }
}

impl Controller for ControllerMock {
    fn get_input_actions(&mut self) -> Vec<Action> {
        let actions = self.actions.clone();
        self.actions.clear();
        actions
    }
}

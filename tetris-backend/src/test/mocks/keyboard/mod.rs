use tetris_core::ui::Keyboard;

#[derive(Debug, Clone)]
pub struct KeyboardMock<const N: usize, InputAction> {
    input_actions: [InputAction; N],
    index: usize,
    default_action: InputAction,
}

impl<const N: usize, InputAction> KeyboardMock<N, InputAction> {
    #[must_use]
    pub const fn new(
        input_actions: [InputAction; N],
        default_action: InputAction,
    ) -> Self {
        Self {
            input_actions,
            index: 0,
            default_action,
        }
    }
}

impl<const N: usize, Action: Clone> Keyboard for KeyboardMock<N, Action> {
    type Action = Action;

    fn action(&mut self) -> Option<Self::Action> {
        let key = self.input_actions.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.cloned();
        }
        Some(self.default_action.clone())
    }
}

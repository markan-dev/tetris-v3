use crate::input_source::{InputSource, InputEvent};

#[derive(Debug, Clone)]
pub struct InputSourceMock<const N: usize> {
    input_actions: [InputEvent; N],
    index: usize,
    default_action: InputEvent,
}

impl<const N: usize> InputSourceMock<N> {
    #[must_use]
    pub const fn new(
        input_actions: [InputEvent; N],
        default_action: InputEvent,
    ) -> Self {
        Self {
            input_actions,
            index: 0,
            default_action,
        }
    }
}

impl<const N: usize> InputSource for InputSourceMock<N> {
    fn read(&mut self) -> Option<InputEvent> {
        let key = self.input_actions.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.default_action)
    }
}

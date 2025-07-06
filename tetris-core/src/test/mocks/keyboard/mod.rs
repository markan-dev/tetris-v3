use crate::{GameEvent, Keyboard};

#[derive(Debug, Clone)]
pub struct KeyboardMock<const N: usize> {
    input_actions: [GameEvent; N],
    index: usize,
    default_action: GameEvent,
}

impl<const N: usize> KeyboardMock<N> {
    #[must_use]
    pub const fn new(
        input_actions: [GameEvent; N],
        default_action: GameEvent,
    ) -> Self {
        Self {
            input_actions,
            index: 0,
            default_action,
        }
    }
}

impl<const N: usize> Keyboard for KeyboardMock<N> {
    fn pool_event(&mut self) -> Option<GameEvent> {
        let key = self.input_actions.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.default_action)
    }
}

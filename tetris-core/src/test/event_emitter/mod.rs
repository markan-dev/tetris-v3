use crate::{EventEmitter, GameEvent};

#[derive(Debug, Clone)]
pub struct EventEmitterMock<const N: usize> {
    input_actions: [GameEvent; N],
    index: usize,
    default_action: GameEvent,
}

impl<const N: usize> EventEmitterMock<N> {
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

impl<const N: usize> EventEmitter for EventEmitterMock<N> {
    fn pool(&mut self) -> Option<GameEvent> {
        let key = self.input_actions.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.default_action)
    }
}

use crate::GameEvent;

pub trait Keyboard {
    fn pool_event(&mut self) -> Option<GameEvent>;
}

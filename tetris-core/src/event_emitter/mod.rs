use crate::GameEvent;

pub trait EventEmitter {
    fn pool(&mut self) -> Option<GameEvent>;
}

use core::time::Duration;

pub trait Ui {
    type GameState;
    fn render(&mut self, state: &Self::GameState, delta: Duration) -> bool;
}

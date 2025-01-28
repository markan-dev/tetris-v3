mod game;
mod state;

pub use game::*;
pub use state::*;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InputAction {
    Game(GameAction),
    State(StateAction),
    Quit,
}

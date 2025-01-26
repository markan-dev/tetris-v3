use game::GameAction;
use state::StateAction;

pub mod game;
pub mod state;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Game(GameAction),
    State(StateAction),
    Quit,
}

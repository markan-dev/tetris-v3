use game::GameAction;
use state::StateAction;

pub(crate) mod game;
pub(crate) mod state;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Game(GameAction),
    State(StateAction),
    Quit,
}

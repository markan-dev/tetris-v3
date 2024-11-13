pub(crate) use game::*;
pub(crate) use state::*;

mod game;
mod state;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Game(GameAction),
    State(StateAction),
    Quit,
}

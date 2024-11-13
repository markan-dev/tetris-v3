use crate::tetris::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameAction {
    Move(Vector2I),
    Rotate(bool),
    HardDrop(bool),
    Hold,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum StateAction {
    Play,
    Pause,
    Resume,
    Quit,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Game(GameAction),
    State(StateAction),
}

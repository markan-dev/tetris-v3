use crate::tetris::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum GameAction {
    Move(Vector2I),
    RotateClockwise(bool),
    HardDrop(bool),
    Hold,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum StateAction {
    Play,
    Pause,
    Resume,
    Quit,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Action {
    Game(GameAction),
    ModifyState(StateAction),
}

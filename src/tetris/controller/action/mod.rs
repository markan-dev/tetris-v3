use crate::tetris::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Action {
    Move(Vector2I),
    RotateClockwise(bool),
    HardDrop(bool),
    Pause,
    Resume,
    Hold,
}

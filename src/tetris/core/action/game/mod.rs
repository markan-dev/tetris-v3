use crate::tetris::core::vector2i::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameAction {
    Move(Vector2I),
    Rotate(bool),
    HardDrop(bool),
    Hold,
}

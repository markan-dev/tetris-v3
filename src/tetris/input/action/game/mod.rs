use crate::core::Vector2I;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GameInputAction {
    Move(Vector2I),
    Rotate(bool),
    HardDrop(bool),
    Hold,
}

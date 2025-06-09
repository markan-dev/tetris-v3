use crate::core::{Vec2I, Vec2U};

#[derive(Default, Clone, Debug)]
pub struct Shape {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
}

impl Shape {
    #[must_use]
    pub const fn new(size: Vec2U, pixels: Vec<Vec2I>) -> Self {
        Self { size, pixels }
    }
}

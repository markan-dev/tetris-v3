use crate::{Vec2I, Vec2U};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

impl Axis {
    #[must_use]
    pub const fn vec2i(self, value: i16) -> Vec2I {
        match self {
            Self::X => Vec2I::new(value, 0),
            Self::Y => Vec2I::new(0, value),
        }
    }

    #[must_use]
    pub const fn vec2u(self, value: usize) -> Vec2U {
        match self {
            Self::X => Vec2U::new(value, 0),
            Self::Y => Vec2U::new(0, value),
        }
    }
}

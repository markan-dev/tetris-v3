use crate::core::{Vec2I, Vec2U};
use crate::ui::sprite::Sprite;

pub struct WrappedArgs {
    pub position: Vec2I,
    pub row_width: u32,
    pub gaps: Vec2U,
}

impl WrappedArgs {
    #[must_use]
    pub const fn new(position: Vec2I, row_width: u32, gaps: Vec2U) -> Self {
        Self {
            position,
            row_width,
            gaps,
        }
    }
}

pub trait Wrap {
    #[must_use]
    fn wrapped(self, args: &WrappedArgs) -> Self;
}

impl Wrap for Vec<Sprite> {
    fn wrapped(self, args: &WrappedArgs) -> Self {
        todo!()
    }
}

impl<const N: usize> Wrap for [Sprite; N] {
    fn wrapped(self, args: &WrappedArgs) -> Self {
        todo!()
    }
}

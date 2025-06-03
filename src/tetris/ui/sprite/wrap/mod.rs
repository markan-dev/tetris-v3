use crate::core::{Vec2I, Vec2U};
use crate::ui::sprite::{Bitmap, Sprite};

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

pub trait WrapList<const N: usize> {
    #[must_use]
    fn wrapped(self, args: &WrappedArgs) -> [Sprite; N];
}

pub trait WrapVec {
    #[must_use]
    fn wrapped(self, args: &WrappedArgs) -> Vec<Sprite>;
}

impl WrapVec for Vec<Bitmap> {
    fn wrapped(self, args: &WrappedArgs) -> Vec<Sprite> {
        todo!()
    }
}

impl<const N: usize> WrapList<N> for [Bitmap; N] {
    fn wrapped(self, args: &WrappedArgs) -> [Sprite; N] {
        todo!()
    }
}

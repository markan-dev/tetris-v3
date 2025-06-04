use crate::core::{Vec2I, Vec2U};
use crate::ui::sprite::Sprite;

#[derive(Clone)]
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
        self.into_iter().map(wrap_sprite(args)).collect()
    }
}

impl<const N: usize> Wrap for [Sprite; N] {
    fn wrapped(self, args: &WrappedArgs) -> Self {
        self.map(wrap_sprite(args))
    }
}

fn wrap_sprite(args: &WrappedArgs) -> impl FnMut(Sprite) -> Sprite {
    let args = args.clone();
    let mut width = 0;
    let mut offset = Vec2U::ZERO;
    move |s| {
        if width == 0 {
            width = s.size.x;
        } else if width + s.size.x > args.row_width {
            width = s.size.x;
            offset.x = 0;
            offset.y += s.size.y + args.gaps.y;
        } else {
            offset.x += s.size.x + args.gaps.x;
            width += s.size.x + args.gaps.x;
        }
        s.positioned(args.position + Vec2I::from(offset))
    }
}

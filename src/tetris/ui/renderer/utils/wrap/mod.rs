use crate::core::{Vec2I, Vec2U};
use crate::ui::renderer::utils::{Position, Size};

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
    type Item;

    #[must_use]
    fn wrapped(self, args: &WrappedArgs) -> (Vec<Self::Item>, Vec2U);
}

impl<I, T> Wrap for I
where
    I: Iterator<Item = T>,
    T: Size + Position,
{
    type Item = T;

    fn wrapped(self, args: &WrappedArgs) -> (Vec<Self::Item>, Vec2U) {
        let mut peekable = self.peekable();
        let mut cur_size = Vec2U::ZERO;
        let mut offset = Vec2U::ZERO;
        let mut max_size = Vec2U::new(
            0,
            peekable.peek().map(|s| s.size().y).unwrap_or_default(),
        );
        let pixels = peekable
            .map({
                |s| {
                    let size = s.size();
                    if cur_size.x == 0 {
                        cur_size = size;
                    } else if cur_size.x + size.x > args.row_width {
                        offset.x = 0;
                        offset.y += cur_size.y + args.gaps.y;
                        max_size.y += cur_size.y + size.y;
                        cur_size = size;
                    } else {
                        offset.x += size.x + args.gaps.x;
                        cur_size.x += size.x + args.gaps.x;
                    }
                    if size.y > cur_size.y {
                        max_size.y = max_size.y - cur_size.y + size.y;
                        cur_size.y = size.y;
                    }
                    if cur_size.x > max_size.x {
                        max_size.x = cur_size.x;
                    }
                    s.positioned(args.position + Vec2I::from(offset))
                }
            })
            .collect();
        (pixels, max_size)
    }
}

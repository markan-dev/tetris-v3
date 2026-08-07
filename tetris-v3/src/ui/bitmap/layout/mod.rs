mod alignment;
mod alignment_axis;

pub use alignment::*;
pub use alignment_axis::*;

use crate::math::{Point, Rect, Size};

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub alignment: Alignment,
    pub container: Option<Rect>,
}

const impl From<Alignment> for Layout {
    fn from(alignment: Alignment) -> Self {
        Self {
            alignment,
            container: None,
        }
    }
}

impl Layout {
    #[must_use]
    pub const fn position(&self, parent_size: Size, content: Size) -> Point {
        let container = match self.container {
            Some(container) => container,
            None => Rect::new(Point::ZERO, parent_size),
        };
        self.alignment.position(container.size, content) + container.origin
    }

    #[must_use]
    pub const fn fixed(position: Point) -> Self {
        Alignment::fixed(position).into()
    }

    #[must_use]
    pub const fn align(alignment: AlignmentAxis) -> Self {
        Alignment::align(alignment).into()
    }
}

mod alignment;
mod alignment_axis;

pub use alignment::*;
pub use alignment_axis::*;

use crate::math::{Point, Rect, Size};

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub alignment: Alignment,
    pub bounds: Option<Rect>,
}

impl Layout {
    #[must_use]
    pub const fn new(alignment: Alignment, bounds: Option<Rect>) -> Self {
        Self { alignment, bounds }
    }

    #[must_use]
    pub const fn at(position: Point) -> Self {
        Self::new(Alignment::from_point(position), None)
    }

    #[must_use]
    pub const fn centered() -> Self {
        Self::new(Alignment::center(), None)
    }

    #[must_use]
    pub const fn aligned(axis: AlignmentAxis) -> Self {
        Self::new(Alignment::uniform(axis), None)
    }

    #[must_use]
    pub const fn resolve_position(
        &self,
        container: Size,
        content: Size,
    ) -> Point {
        let bounds = match self.bounds {
            Some(bounds) => bounds,
            None => Rect::new(Point::ZERO, container),
        };
        let offset = self.alignment.compute_offset(bounds.size, content);
        bounds.origin + offset
    }
}

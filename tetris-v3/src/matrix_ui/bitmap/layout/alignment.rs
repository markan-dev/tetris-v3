use crate::core::math::{Point, Size};
use crate::matrix_ui::bitmap::layout::AlignmentAxis;

#[derive(Debug, Clone, Copy)]
pub struct Alignment {
    pub vertical: AlignmentAxis,
    pub horizontal: AlignmentAxis,
}

impl Alignment {
    #[must_use]
    pub const fn from_point(point: Point) -> Self {
        Self {
            vertical: AlignmentAxis::Fixed(point.y),
            horizontal: AlignmentAxis::Fixed(point.x),
        }
    }

    #[must_use]
    pub const fn uniform(axis: AlignmentAxis) -> Self {
        Self {
            vertical: axis,
            horizontal: axis,
        }
    }

    #[must_use]
    pub const fn center() -> Self {
        Self::uniform(AlignmentAxis::Center)
    }

    #[must_use]
    pub const fn compute_offset(self, bounds: Size, content: Size) -> Point {
        let x = self.horizontal.offset(bounds.width, content.width, false);
        let y = self.vertical.offset(bounds.height, content.height, true);
        Point::new(x, y)
    }
}

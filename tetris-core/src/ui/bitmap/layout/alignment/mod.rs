use crate::math::{Point, Size};
use crate::ui::bitmap::layout::AlignmentAxis;

#[derive(Debug, Clone, Copy)]
pub struct Alignment {
    pub vertical: AlignmentAxis,
    pub horizontal: AlignmentAxis,
}

impl Alignment {
    #[must_use]
    pub const fn position(self, container: Size, content: Size) -> Point {
        let x = self
            .horizontal
            .position(container.width, content.width, false);
        let y = self
            .vertical
            .position(container.height, content.height, true);
        Point::new(x, y)
    }

    #[must_use]
    pub const fn fixed(position: Point) -> Self {
        Self {
            vertical: AlignmentAxis::Fixed(position.y),
            horizontal: AlignmentAxis::Fixed(position.x),
        }
    }

    #[must_use]
    pub const fn align(alignment: AlignmentAxis) -> Self {
        Self {
            vertical: alignment,
            horizontal: alignment,
        }
    }
}

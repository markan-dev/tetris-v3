use crate::math::{Point, Size};
use crate::ui::bitmap::Alignment;

#[derive(Debug, Clone, Copy)]
pub enum Location {
    At(Point),
    Align(Alignment),
    CustomAlign {
        vertical: Alignment,
        horizontal: Alignment,
    },
    VerticalAlign {
        align: Alignment,
        x: i32,
    },
    HorizontalAlign {
        align: Alignment,
        y: i32,
    },
}

impl Location {
    #[must_use]
    pub const fn position(self, container: Size, content: Size) -> Point {
        match self {
            Self::At(position) => position,
            Self::Align(align) => Point::new(
                align.position(container.width, content.width, false),
                align.position(container.height, content.height, true),
            ),
            Self::CustomAlign {
                vertical,
                horizontal,
            } => Point::new(
                horizontal.position(container.width, content.width, false),
                vertical.position(container.height, content.height, true),
            ),
            Self::VerticalAlign { align, x } => Point::new(
                x,
                align.position(container.height, content.height, true),
            ),
            Self::HorizontalAlign { align, y } => Point::new(
                align.position(container.width, content.width, false),
                y,
            ),
        }
    }
}

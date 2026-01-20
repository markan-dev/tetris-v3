use crate::ui::bitmap::options::Alignment;
use crate::math::{Point, Size};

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
            Self::At(pos) => pos,
            Self::Align(align) => Point::new(
                align.position(container.x, content.x, false),
                align.position(container.y, content.y, true),
            ),
            Self::CustomAlign {
                vertical,
                horizontal,
            } => Point::new(
                horizontal.position(container.x, content.x, false),
                vertical.position(container.y, content.y, true),
            ),
            Self::VerticalAlign { align, x } => {
                Point::new(x, align.position(container.y, content.y, true))
            }
            Self::HorizontalAlign { align, y } => {
                Point::new(align.position(container.x, content.x, false), y)
            }
        }
    }
}

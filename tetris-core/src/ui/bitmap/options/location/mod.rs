use crate::ui::bitmap::options::Alignment;
use crate::math::{Vec2, Vec2U};

#[derive(Debug, Clone, Copy)]
pub enum Location {
    At(Vec2),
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
    pub const fn position(self, container: Vec2U, content: Vec2U) -> Vec2 {
        match self {
            Self::At(pos) => pos,
            Self::Align(align) => Vec2::new(
                align.position(container.x, content.x, false),
                align.position(container.y, content.y, true),
            ),
            Self::CustomAlign {
                vertical,
                horizontal,
            } => Vec2::new(
                horizontal.position(container.x, content.x, false),
                vertical.position(container.y, content.y, true),
            ),
            Self::VerticalAlign { align, x } => {
                Vec2::new(x, align.position(container.y, content.y, true))
            }
            Self::HorizontalAlign { align, y } => {
                Vec2::new(align.position(container.x, content.x, false), y)
            }
        }
    }
}

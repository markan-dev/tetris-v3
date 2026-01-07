use crate::features::ui::bitmap::options::Alignment;
use crate::math::{Vec2I, Vec2U};

#[derive(Debug, Clone, Copy)]
pub enum Location {
    At(Vec2I),
    Align(Alignment),
    CustomAlign {
        vertical: Alignment,
        horizontal: Alignment,
    },
    VerticalAlign {
        align: Alignment,
        x: i16,
    },
    HorizontalAlign {
        align: Alignment,
        y: i16,
    },
}

impl Location {
    #[must_use]
    pub const fn position(self, container: Vec2U, content: Vec2U) -> Vec2I {
        match self {
            Self::At(pos) => pos,
            Self::Align(align) => Vec2I::new(
                align.position(container.x, content.x, false),
                align.position(container.y, content.y, true),
            ),
            Self::CustomAlign {
                vertical,
                horizontal,
            } => Vec2I::new(
                horizontal.position(container.x, content.x, false),
                vertical.position(container.y, content.y, true),
            ),
            Self::VerticalAlign { align, x } => {
                Vec2I::new(x, align.position(container.y, content.y, true))
            }
            Self::HorizontalAlign { align, y } => {
                Vec2I::new(align.position(container.x, content.x, false), y)
            }
        }
    }
}

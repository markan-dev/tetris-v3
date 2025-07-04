use crate::constants::BORDER_COUNT;
use crate::{RectI, Vec2I, Vec2U};

#[derive(Debug, Clone, Copy)]
pub enum BorderWidth {
    Left(usize),
    Right(usize),
    Top(usize),
    Bottom(usize),
    Horizontal(usize),
    Vertical(usize),
    All(usize),
    Custom {
        top: usize,
        right: usize,
        bottom: usize,
        left: usize,
    },
}

impl BorderWidth {
    #[must_use]
    pub const fn rectangles(
        self,
        content: Vec2U,
    ) -> [Option<RectI>; BORDER_COUNT] {
        match self {
            Self::Left(width) => {
                [Some(border_left(content, width)), None, None, None]
            }
            Self::Right(width) => {
                [Some(border_right(content, width)), None, None, None]
            }
            Self::Top(width) => {
                [Some(border_top(content, width)), None, None, None]
            }
            Self::Bottom(width) => {
                [Some(border_bottom(content, width)), None, None, None]
            }
            Self::Horizontal(width) => [
                Some(border_left(content, width)),
                Some(border_right(content, width)),
                None,
                None,
            ],
            Self::Vertical(width) => [
                Some(border_top(content, width)),
                Some(border_bottom(content, width)),
                None,
                None,
            ],
            Self::All(width) => [
                Some(border_left(content, width)),
                Some(border_right(content, width)),
                Some(border_top(content, width)),
                Some(border_bottom(content, width)),
            ],
            Self::Custom {
                top,
                right,
                bottom,
                left,
            } => [
                Some(border_left(content, left)),
                Some(border_right(content, right)),
                Some(border_top(content, top)),
                Some(border_bottom(content, bottom)),
            ],
        }
    }
}

#[must_use]
const fn border_left(content: Vec2U, width: usize) -> RectI {
    RectI::new(
        Vec2I::from_scalar(-(width as i16)),
        Vec2U::new(width, content.y + 2 * width),
    )
}

#[must_use]
const fn border_right(content: Vec2U, width: usize) -> RectI {
    RectI::new(
        Vec2I::new(content.x as i16, -(width as i16)),
        Vec2U::new(width, content.y + 2 * width),
    )
}

#[must_use]
const fn border_top(content: Vec2U, width: usize) -> RectI {
    RectI::new(
        Vec2I::from_scalar(-(width as i16)),
        Vec2U::new(content.x + 2 * width, width),
    )
}

#[must_use]
const fn border_bottom(content: Vec2U, width: usize) -> RectI {
    RectI::new(
        Vec2I::new(-(width as i16), content.y as i16),
        Vec2U::new(content.x + 2 * width, width),
    )
}

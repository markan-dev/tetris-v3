use crate::constants::BORDER_C;
use crate::math::{Point, Rect, Size};

#[derive(Debug, Clone, Copy)]
pub enum Border {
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

impl Border {
    #[must_use]
    pub const fn rectangles(self, content: Size) -> [Option<Rect>; BORDER_C] {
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
const fn border_left(content: Size, width: usize) -> Rect {
    Rect::new(
        Point::from(-(width as i32)),
        Size::new(width, content.height + 2 * width),
    )
}

#[must_use]
const fn border_right(content: Size, width: usize) -> Rect {
    Rect::new(
        Point::new(content.width as i32, -(width as i32)),
        Size::new(width, content.height + 2 * width),
    )
}

#[must_use]
const fn border_top(content: Size, width: usize) -> Rect {
    Rect::new(
        Point::from(-(width as i32)),
        Size::new(content.width + 2 * width, width),
    )
}

#[must_use]
const fn border_bottom(content: Size, width: usize) -> Rect {
    Rect::new(
        Point::new(-(width as i32), content.height as i32),
        Size::new(content.width + 2 * width, width),
    )
}

use tetris_core::math::{Point, Rect, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Border {
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
    pub left: usize,
}

impl Border {
    pub const NONE: Self = Self::new(0, 0, 0, 0);

    #[must_use]
    pub const fn all(size: usize) -> Self {
        Self {
            top: size,
            right: size,
            bottom: size,
            left: size,
        }
    }

    #[must_use]
    pub const fn horizontal(size: usize) -> Self {
        Self {
            right: size,
            left: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn vertical(size: usize) -> Self {
        Self {
            top: size,
            bottom: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn left(size: usize) -> Self {
        Self {
            left: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn right(size: usize) -> Self {
        Self {
            right: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn top(size: usize) -> Self {
        Self {
            top: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn bottom(size: usize) -> Self {
        Self {
            bottom: size,
            ..Self::NONE
        }
    }

    #[must_use]
    pub const fn new(
        top: usize,
        right: usize,
        bottom: usize,
        left: usize,
    ) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    #[must_use]
    pub const fn rectangles(&self, content: Size) -> [Rect; 4] {
        let full_width = self.left + content.width + self.right;
        [
            Rect::new(
                Point::new(-(self.left as i32), 0),
                Size::new(self.left, content.height),
            ),
            Rect::new(
                Point::new(content.width as i32, 0),
                Size::new(self.right, content.height),
            ),
            Rect::new(
                Point::new(-(self.left as i32), -(self.top as i32)),
                Size::new(full_width, self.top),
            ),
            Rect::new(
                Point::new(-(self.left as i32), content.height as i32),
                Size::new(full_width, self.bottom),
            ),
        ]
    }
}

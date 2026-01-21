use core::fmt::{self, Debug};
use core::ops::Index;

use crate::math::{Point, Rect};
use crate::ui::bitmap::buf_content;

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_empty(pixel: &bool) -> bool {
    !pixel
}

#[derive(Clone, PartialEq, Eq)]
pub struct Glyph<const X: usize, const Y: usize = X> {
    buf: [[bool; X]; Y],
    content: Rect,
}

impl<const X: usize, const Y: usize> Glyph<X, Y> {
    #[must_use]
    pub const fn new(buf: [[bool; X]; Y]) -> Self {
        Self {
            buf,
            content: buf_content(&buf, &is_empty),
        }
    }

    #[must_use]
    pub const fn content(&self) -> &Rect {
        &self.content
    }
}

impl<const X: usize, const Y: usize> const Index<Point> for Glyph<X, Y> {
    type Output = bool;

    fn index(&self, index: Point) -> &Self::Output {
        &self.buf[index]
    }
}

impl<const X: usize, const Y: usize> Debug for Glyph<X, Y> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if X == 0 || Y == 0 {
            writeln!(f, "empty")?;
            return Ok(());
        }
        writeln!(f)?;
        for y in 0..Y {
            write!(f, "[")?;

            let row = self.buf[y];
            let mut separator = "";
            for pixel in row {
                write!(f, "{separator}")?;
                separator = " ";
                write!(f, "{}", if pixel { "0" } else { "." })?;
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

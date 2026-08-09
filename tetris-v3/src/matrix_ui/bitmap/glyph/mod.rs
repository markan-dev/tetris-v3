use core::fmt::{self, Debug};
use core::ops::Index;

use crate::math::{Point, Rect};
use crate::matrix_ui::bitmap::buffer_bounds;

#[derive(Clone, PartialEq, Eq)]
pub struct Glyph<const X: usize, const Y: usize = X> {
    buf: [[Option<bool>; X]; Y],
    bounds: Rect,
}

impl<const X: usize, const Y: usize> Glyph<X, Y> {
    #[must_use]
    pub const fn new(buf: [[Option<bool>; X]; Y]) -> Self {
        Self {
            buf,
            bounds: buffer_bounds(&buf),
        }
    }

    #[must_use]
    pub const fn bounds(&self) -> &Rect {
        &self.bounds
    }
}

const impl<const X: usize, const Y: usize> Index<Point> for Glyph<X, Y> {
    type Output = Option<bool>;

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
                let char =
                    pixel.map_or(".", |filled| if filled { "1" } else { "0" });
                write!(f, "{char}")?;
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

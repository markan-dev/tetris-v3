#[cfg(feature = "console")]
use std::fmt::{self, Debug};

use tetris_engine::ui::ColorId;
use tetris_engine::utils::{RangeI16, RangeUsize, max_usize, min_usize};
use tetris_engine::{Vec2I, Vec2U};

use crate::rectangle::Rectangle;

#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize = X> {
    pub buf: [[Option<ColorId>; X]; Y],
}

#[cfg(feature = "console")]
impl<const X: usize, const Y: usize> Debug for Bitmap<X, Y> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if X == 0 || Y == 0 {
            write!(f, "empty")?;
            return Ok(());
        }
        writeln!(f)?;
        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            write!(f, "[")?;
            let mut range = RangeUsize(0, X);
            let first_index = range.next().unwrap();
            if let Some(id) = self.buf[y][first_index] {
                write!(f, "{}", id.0)?;
            } else {
                write!(f, ".")?;
            }
            while let Some(x) = range.next() {
                if let Some(id) = self.buf[y][x] {
                    write!(f, " {}", id.0)?;
                } else {
                    write!(f, " .")?;
                }
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

#[macro_export]
macro_rules! bitmap {
    ( $( [$( $id:tt )+] )* ) => {
        Bitmap::from_buf(
            [$(
                [$(
                    bitmap!($id)
                ),+]
            ),*]
        )
    };
    ($id:expr) => {
        Some(ColorId($id))
    };
    (.) => {
        None
    }
}

impl<const X: usize, const Y: usize> Default for Bitmap<X, Y> {
    fn default() -> Self {
        Self {
            buf: [[None; X]; Y],
        }
    }
}

impl<const X: usize, const Y: usize> Bitmap<X, Y> {
    #[must_use]
    pub const fn new() -> Self {
        Self::from_buf([[None; X]; Y])
    }

    #[must_use]
    pub const fn from_buf(buf: [[Option<ColorId>; X]; Y]) -> Self {
        Self { buf }
    }

    #[must_use]
    pub const fn filled(color_id: ColorId) -> Self {
        Self::from_buf([[Some(color_id); X]; Y])
    }

    #[must_use]
    pub const fn fill(mut self, color_id: ColorId) -> Self {
        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, X);
            while let Some(x) = range.next() {
                if self.buf[y][x].is_none() {
                    self.buf[y][x] = Some(color_id);
                }
            }
        }
        self
    }

    #[must_use]
    pub const fn scale<const NEW_X: usize, const NEW_Y: usize>(
        self,
        scale: usize,
    ) -> Bitmap<NEW_X, NEW_Y> {
        let mut scaled = Bitmap::new();
        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, X);
            while let Some(x) = range.next() {
                if let Some(color_id) = self.buf[y][x] {
                    insert_pixel(
                        &mut scaled.buf,
                        Vec2U::new(x, y).scaled(scale).as_vec2i(),
                        scale,
                        color_id,
                    );
                }
            }
        }
        scaled
    }

    #[must_use]
    pub const fn center(mut self) -> Self {
        let content = Self::content_area(&self.buf);
        let centered_pos = Vec2U::new(
            (X - content.size.x) / 2,
            (Y - content.size.y).div_ceil(2),
        )
        .as_vec2i();
        let lookup_buf = self.buf;
        let size_as_vec2i = content.size.as_vec2i();
        self.buf = [[None; X]; Y];
        let mut range = RangeI16(0, size_as_vec2i.y);
        while let Some(y) = range.next() {
            let mut range = RangeI16(0, size_as_vec2i.x);
            while let Some(x) = range.next() {
                let pos = Vec2I::new(x, y);
                let lookup = pos.translated(content.position).as_vec2u();
                let Vec2U { x, y } = pos.translated(centered_pos).as_vec2u();
                self.buf[y][x] = lookup_buf[lookup.y][lookup.x];
            }
        }
        self
    }

    #[must_use]
    pub const fn insert<const OTHER_X: usize, const OTHER_Y: usize>(
        mut self,
        bitmap: &Bitmap<OTHER_X, OTHER_Y>,
        position: Vec2I,
    ) -> Self {
        let mut range = RangeUsize(0, OTHER_Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, OTHER_X);
            while let Some(x) = range.next() {
                let pos = Vec2U::new(x, y).translated(position);
                if Vec2U::new(X, Y).valid_position(pos.as_vec2i())
                    && bitmap.buf[y][x].is_some()
                {
                    self.buf[pos.y][pos.x] = bitmap.buf[y][x];
                }
            }
        }
        self
    }

    #[must_use]
    pub const fn colorize(mut self, color_id: ColorId) -> Self {
        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, X);
            while let Some(x) = range.next() {
                if self.buf[y][x].is_some() {
                    self.buf[y][x] = Some(color_id);
                }
            }
        }
        self
    }

    #[must_use]
    pub const fn outline(mut self) -> Self {
        let lookup_buf = self.buf;
        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, X);
            while let Some(x) = range.next() {
                if lookup_buf[y][x].is_some()
                    && Self::surrounded(y, x, &lookup_buf)
                {
                    self.buf[y][x] = None;
                }
            }
        }
        self
    }

    const fn surrounded(
        pixel_y: usize,
        pixel_x: usize,
        buf: &[[Option<ColorId>; X]; Y],
    ) -> bool {
        if pixel_x == 0 || pixel_x == X - 1 || pixel_y == 0 || pixel_y == Y - 1
        {
            return false;
        }
        let mut range = RangeUsize(pixel_y - 1, pixel_y + 2);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(pixel_x - 1, pixel_x + 2);
            while let Some(x) = range.next() {
                if !(x == pixel_x && y == pixel_y) && buf[y][x].is_none() {
                    return false;
                }
            }
        }
        true
    }

    const fn content_area(buf: &[[Option<ColorId>; X]; Y]) -> Rectangle {
        if X == 0 || Y == 0 {
            return Rectangle::EMPTY;
        }
        let mut min_x = X;
        let mut max_x = 0;
        let mut min_y = Y;
        let mut max_y = 0;

        let mut range = RangeUsize(0, Y);
        while let Some(y) = range.next() {
            let mut range = RangeUsize(0, X);
            while let Some(x) = range.next() {
                if buf[y][x].is_some() {
                    min_x = min_usize(min_x, x);
                    max_x = max_usize(max_x, x);
                    min_y = min_usize(min_y, y);
                    max_y = max_usize(max_y, y);
                }
            }
        }
        if min_x == X {
            return Rectangle::EMPTY;
        }
        Rectangle::new(
            Vec2U::new(min_x, min_y).as_vec2i(),
            Vec2U::new(max_x - min_x + 1, max_y - min_y + 1),
        )
    }
}

const fn insert_pixel<const NEW_X: usize, const NEW_Y: usize>(
    buf: &mut [[Option<ColorId>; NEW_X]; NEW_Y],
    pos: Vec2I,
    size: usize,
    color_id: ColorId,
) {
    let mut range = RangeUsize(0, size);
    while let Some(y) = range.next() {
        let mut range = RangeUsize(0, size);
        while let Some(x) = range.next() {
            let pos = Vec2U::new(x, y).translated(pos);
            if Vec2U::new(NEW_X, NEW_Y).valid_position(pos.as_vec2i()) {
                buf[pos.y][pos.x] = Some(color_id);
            }
        }
    }
}

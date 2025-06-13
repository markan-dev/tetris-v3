use crate::core::Vec2I;
use crate::ui::color::ColorId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap<const X: usize, const Y: usize> {
    pub buf: [[Option<ColorId>; X]; Y],
    pub position: Vec2I,
}

impl<const X: usize, const Y: usize> Default for Bitmap<X, Y> {
    fn default() -> Self {
        Self {
            buf: [[None; X]; Y],
            position: Vec2I::ZERO,
        }
    }
}

impl<const X: usize, const Y: usize> Bitmap<X, Y> {
    #[must_use]
    pub const fn new(buf: [[Option<ColorId>; X]; Y], position: Vec2I) -> Self {
        Self { buf, position }
    }

    #[must_use]
    pub const fn rect(color_id: ColorId, position: Vec2I) -> Self {
        Self {
            buf: [[Some(color_id); X]; Y],
            position,
        }
    }

    #[must_use]
    pub const fn centered(self) -> Self {
        self
    }

    #[must_use]
    pub fn colored(self, color_id: ColorId) -> Self {
        Self {
            buf: self.buf.map(|r| r.map(|f| f.map(|_| color_id))),
            ..self
        }
    }

    #[must_use]
    pub fn outline(self) -> Self {
        let mut buf = self.buf;
        (0..X).for_each(|x| {
            (0..Y).for_each(move |y| {
                if self.buf[y][x].is_some()
                    && pixel_surrounded(
                        Vec2I::new(x as i16, y as i16),
                        &self.buf,
                    )
                {
                    buf[y][x] = None;
                }
            });
        });
        Self { buf, ..self }
    }
}

fn pixel_surrounded<const X: usize, const Y: usize>(
    pixel: Vec2I,
    lookup: &[[Option<ColorId>; X]; Y],
) -> bool {
    (pixel.x - 1..=pixel.x + 1)
        .flat_map(|x| {
            (pixel.y - 1..=pixel.y + 1).map(move |y| Vec2I::new(x, y))
        })
        .filter(|p| *p != pixel)
        .all(|p| lookup[p.y as usize][p.x as usize].is_some())
}

use crate::features::bitmap::{Area, Bitmap};
use crate::ui::ColorId;
use crate::{Vec2I, Vec2U};

#[derive(Clone)]
pub struct Buffer<const X: usize, const Y: usize = X> {
    buf: [[ColorId; X]; Y],
    changed: bool,
}

impl<const X: usize, const Y: usize> Default for Buffer<X, Y> {
    fn default() -> Self {
        Self {
            buf: [[ColorId::BLACK; X]; Y],
            changed: false,
        }
    }
}

impl<const X: usize, const Y: usize> Buffer<X, Y> {
    const SIZE: Vec2U = Vec2U::new(X, Y);

    pub fn draw<const BITMAP_WIDTH: usize, const BITMAP_HEIGHT: usize>(
        &mut self,
        bitmap: &Bitmap<BITMAP_WIDTH, BITMAP_HEIGHT>,
        position: Vec2I,
    ) {
        for y in 0..bitmap.area.size.y {
            for x in 0..bitmap.area.size.x {
                let offset = Vec2U::new(x, y);
                let bitmap_position = bitmap.area.position + offset;
                let buf_position = position + bitmap_position.as_vec2i();
                if let Some(color_id) = bitmap.buf_at(bitmap_position)
                    && Self::SIZE.valid_position(buf_position)
                {
                    let Vec2U { x, y } = buf_position.as_vec2u();
                    self.buf[y][x] = *color_id;
                    self.changed = true;
                }
            }
        }
    }

    pub fn fill_area(&mut self, area: Area, color_id: ColorId) {
        for y in 0..area.size.y {
            for x in 0..area.size.x {
                let offset = Vec2U::new(x, y);
                let position = (area.position + offset).as_vec2i();
                if Self::SIZE.valid_position(position) {
                    let Vec2U { x, y } = position.as_vec2u();
                    self.buf[y][x] = color_id;
                    self.changed = true;
                }
            }
        }
    }

    pub const fn changed(&mut self) -> bool {
        let changed = self.changed;
        self.changed = false;
        changed
    }

    #[must_use]
    pub const fn buf(&self) -> &[[ColorId; X]; Y] {
        &self.buf
    }
}

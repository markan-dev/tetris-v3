use crate::app::ui::ColorId;
use crate::features::bitmap::Bitmap;
use crate::math::{RectI, Vec2I, Vec2U};

#[derive(Debug, Clone)]
pub struct Buffer<const X: usize, const Y: usize> {
    buf: [[ColorId; X]; Y],
    changed: bool,
}

impl<const X: usize, const Y: usize> Default for Buffer<X, Y> {
    fn default() -> Self {
        Self {
            buf: [[ColorId::BLACK; _]; _],
            changed: false,
        }
    }
}

impl<const X: usize, const Y: usize> Buffer<X, Y> {
    const SIZE: Vec2U = Vec2U::new(X, Y);

    pub fn draw<const BMP_X: usize, const BMP_Y: usize>(
        &mut self,
        bitmap: &Bitmap<BMP_X, BMP_Y>,
        position: Vec2I,
    ) {
        let size = bitmap.size();
        for y in 0..size.y {
            for x in 0..size.x {
                let bitmap_position = Vec2U::new(x, y);
                let buf_position = position + bitmap_position.as_vec2i();
                if let Some(color_id) = bitmap.at(bitmap_position)
                    && Self::SIZE.valid_position(buf_position)
                {
                    let Vec2U { x, y } = buf_position.as_vec2u();
                    self.buf[y][x] = *color_id;
                    self.changed = true;
                }
            }
        }
    }

    pub fn draw_rect(&mut self, rect: RectI, color_id: ColorId) {
        for y in 0..rect.size.y {
            for x in 0..rect.size.x {
                let offset = Vec2U::new(x, y);
                let position = rect.position + offset.as_vec2i();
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

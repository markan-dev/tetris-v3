use crate::features::ui::bitmap::Bitmap;
use crate::math::{RectI, Vec2I, Vec2U};
use crate::ui::ColorId;

#[derive(Debug, Clone)]
pub struct DisplayBuf<const X: usize, const Y: usize> {
    buf: [[ColorId; X]; Y],
    changed: bool,
}

impl<const X: usize, const Y: usize> Default for DisplayBuf<X, Y> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const X: usize, const Y: usize> DisplayBuf<X, Y> {
    const SIZE: Vec2U = Vec2U::new(X, Y);

    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [[ColorId::BLACK; X]; Y],
            changed: true,
        }
    }

    pub fn draw<const BMP_X: usize, const BMP_Y: usize>(
        &mut self,
        bitmap: &Bitmap<BMP_X, BMP_Y>,
        position: Vec2I,
    ) {
        let size = bitmap.size();
        for y in 0..size.y {
            for x in 0..size.x {
                let bitmap_pos = Vec2U::new(x, y);
                let buf_pos = position + bitmap_pos.as_vec2i();
                if let Some(color_id) = bitmap.at(bitmap_pos)
                    && Self::SIZE.valid_pos(buf_pos)
                {
                    let Vec2U { x, y } = buf_pos.as_vec2u();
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
                if Self::SIZE.valid_pos(position) {
                    let Vec2U { x, y } = position.as_vec2u();
                    self.buf[y][x] = color_id;
                    self.changed = true;
                }
            }
        }
    }

    #[must_use]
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

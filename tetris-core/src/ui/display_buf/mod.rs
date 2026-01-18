use core::ops::{Index, IndexMut};

use crate::math::{Rect, Size, Vec2};
use crate::ui::ColorId;
use crate::ui::bitmap::Bitmap;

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
    const SIZE: Size = Size::new(X, Y);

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
        position: Vec2,
    ) {
        let content = bitmap.content();
        for y in 0..content.size.y {
            for x in 0..content.size.x {
                let offset = Vec2::new(x as i32, y as i32);
                let content_pos = content.position + offset;
                let buf_pos = position + offset;
                if let Some(color_id) = bitmap[content_pos]
                    && buf_pos.is_in_bounds(Self::SIZE)
                {
                    self[buf_pos] = color_id;
                    self.changed = true;
                }
            }
        }
    }

    pub fn draw_rect(&mut self, rect: Rect, color_id: ColorId) {
        for y in 0..rect.size.y {
            for x in 0..rect.size.x {
                let offset = Vec2::new(x as i32, y as i32);
                let position = rect.position + offset;
                if position.is_in_bounds(Self::SIZE) {
                    let Size { x, y } = Size::from(position);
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

impl<const X: usize, const Y: usize> const IndexMut<Vec2> for DisplayBuf<X, Y> {
    fn index_mut(&mut self, index: Vec2) -> &mut Self::Output {
        &mut self.buf[index.y as usize][index.x as usize]
    }
}

impl<const X: usize, const Y: usize> const Index<Vec2> for DisplayBuf<X, Y> {
    type Output = ColorId;

    fn index(&self, index: Vec2) -> &Self::Output {
        &self.buf[index.y as usize][index.x as usize]
    }
}

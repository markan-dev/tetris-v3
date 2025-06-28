use tetris_core::ui::ColorId;
use tetris_core::{Vec2I, Vec2U};

use crate::bitmap::Bitmap;

#[derive(Clone)]
pub struct UiBuffer<const X: usize, const Y: usize> {
    pub buf: [[ColorId; X]; Y],
}

impl<const X: usize, const Y: usize> Default for UiBuffer<X, Y> {
    fn default() -> Self {
        Self {
            buf: [[ColorId::BLACK; X]; Y],
        }
    }
}

impl<const X: usize, const Y: usize> UiBuffer<X, Y> {
    pub fn draw<const BITMAP_WIDTH: usize, const BITMAP_HEIGHT: usize>(
        &mut self,
        bitmap: &Bitmap<BITMAP_WIDTH, BITMAP_HEIGHT>,
        position: Vec2I,
    ) {
        self.draw_bitmap(bitmap, position, true);
    }

    pub fn cover<const BITMAP_WIDTH: usize, const BITMAP_HEIGHT: usize>(
        &mut self,
        bitmap: &Bitmap<BITMAP_WIDTH, BITMAP_HEIGHT>,
        position: Vec2I,
    ) {
        self.draw_bitmap(bitmap, position, false);
    }

    fn draw_bitmap<const BITMAP_WIDTH: usize, const BITMAP_HEIGHT: usize>(
        &mut self,
        bitmap: &Bitmap<BITMAP_WIDTH, BITMAP_HEIGHT>,
        position: Vec2I,
        use_colors: bool,
    ) {
        for y in 0..bitmap.content.size.y {
            for x in 0..bitmap.content.size.x {
                let offset = bitmap.content.position.as_vec2i();
                let bitmap_pos = Vec2U::new(x, y).translated(offset);
                let color_id = bitmap.buf[bitmap_pos.y][bitmap_pos.x];
                let buf_pos = position + bitmap_pos.as_vec2i();
                if let Some(id) = color_id
                    && Vec2U::new(X, Y).valid_position(buf_pos)
                {
                    let Vec2U { x, y } = buf_pos.as_vec2u();
                    let id = if use_colors { id } else { ColorId::BLACK };
                    self.buf[y][x] = id;
                }
            }
        }
    }
}

use std::borrow::Cow;

use crate::core::{Vec2I, Vec2U};
use crate::ui::ColorId;
use crate::ui::components::renderer::Sprite;

#[derive(Clone)]
pub struct UiBuffer<const X: usize, const Y: usize> {
    buffer: [[ColorId; X]; Y],
    changed: bool,
    bg_color: ColorId,
    modal: Vec<Sprite>,
}

impl<const X: usize, const Y: usize> UiBuffer<X, Y> {
    #[must_use]
    pub const fn new(bg_color: ColorId) -> Self {
        Self {
            buffer: [[bg_color; X]; Y],
            changed: false,
            bg_color,
            modal: Vec::new(),
        }
    }

    pub fn buffer(&mut self) -> Option<Cow<[[ColorId; X]; Y]>> {
        self.changed.then_some({
            self.changed = false;
            if self.modal.is_empty() {
                Cow::Borrowed(&self.buffer)
            } else {
                let mut buffer = self.buffer;
                self.modal.iter().for_each(|s| {
                    Self::draw_on_buffer(&mut buffer, &s.pixels, s.color_id);
                });
                Cow::Owned(buffer)
            }
        })
    }

    fn draw_on_buffer(
        buffer: &mut [[ColorId; X]; Y],
        pixels: &[Vec2I],
        color_id: ColorId,
    ) {
        for pixel in pixels {
            let pos = Vec2U::from(*pixel);
            if Self::position_is_valid(pos) {
                buffer[pos.y as usize][pos.x as usize] = color_id;
            }
        }
    }

    pub const fn clear(&mut self) {
        self.buffer = [[self.bg_color; X]; Y];
        self.changed = true;
    }

    fn position_is_valid(position: Vec2U) -> bool {
        (0..X).contains(&(position.x as usize))
            && (0..Y).contains(&(position.y as usize))
    }

    #[allow(clippy::cast_sign_loss)]
    pub fn draw(&mut self, sprite: &Sprite) {
        Self::draw_on_buffer(&mut self.buffer, &sprite.pixels, sprite.color_id);
        self.changed = true;
    }

    #[allow(clippy::cast_sign_loss)]
    pub fn cover(&mut self, sprite: &Sprite) {
        Self::draw_on_buffer(&mut self.buffer, &sprite.pixels, self.bg_color);
        self.changed = true;
    }

    pub fn draw_many(&mut self, sprites: &[Sprite]) {
        for sprite in sprites {
            self.draw(sprite);
        }
    }

    pub fn cover_many(&mut self, sprites: &[Sprite]) {
        for sprite in sprites {
            self.cover(sprite);
        }
    }

    pub fn draw_modal(&mut self, modal: Vec<Sprite>) {
        self.modal.extend(modal);
        self.changed = true;
    }

    pub fn cover_modal(&mut self) {
        self.modal.clear();
        self.changed = true;
    }
}

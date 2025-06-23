use tetris_engine::ui::ColorId;

#[derive(Clone)]
pub struct UiBuffer<const X: usize, const Y: usize> {
    buffer: [[ColorId; X]; Y],
    changed: bool,
}

impl<const X: usize, const Y: usize> Default for UiBuffer<X, Y> {
    fn default() -> Self {
        Self {
            buffer: [[ColorId::BLACK; X]; Y],
            changed: false,
        }
    }
}

impl<const X: usize, const Y: usize> UiBuffer<X, Y> {
    pub const fn buffer(&mut self) -> Option<&[[ColorId; X]; Y]> {
        if self.changed {
            self.changed = false;
            return Some(&self.buffer);
        }
        None
    }
}

use crate::core::Vec2U;
use crate::ui::renderer::{Shape, Sprite};

pub trait Size {
    fn size(&self) -> Vec2U;
}

impl Size for Sprite {
    fn size(&self) -> Vec2U {
        self.size
    }
}
impl Size for Shape {
    fn size(&self) -> Vec2U {
        self.size
    }
}

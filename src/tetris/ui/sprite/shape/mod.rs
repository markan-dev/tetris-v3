use crate::core::{Vec2I, Vec2U};

#[derive(Default, Clone)]
pub struct Shape {
    pub size: Vec2U,
    pub pixels: Vec<Vec2I>,
}

impl Shape {
    #[must_use]
    pub fn new(size: Vec2U, pixels: Option<Vec<Vec2I>>) -> Self {
        Self {
            size,
            pixels: pixels.unwrap_or_else(|| {
                let size = Vec2I::from(size);
                (0..size.y)
                    .flat_map(|y| (0..size.x).map(move |x| Vec2I::new(x, y)))
                    .collect()
            }),
        }
    }
}

use crate::core::{Vec2I, Vec2U};

pub trait Scale {
    #[must_use]
    fn scaled(self, scale: u32) -> Self;
}

impl Scale for Vec2I {
    #[allow(clippy::cast_possible_wrap)]
    fn scaled(self, scale: u32) -> Self {
        Self {
            x: self.x * scale as i32,
            y: self.y * scale as i32,
        }
    }
}
impl Scale for Vec2U {
    fn scaled(self, scale: u32) -> Self {
        Self {
            x: self.x * scale,
            y: self.y * scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_scaled_vec2i() {
        let vector = Vec2I::new(4, 3);
        let scaled = vector.scaled(2);

        assert_eq!(scaled, Vec2I::new(8, 6));
    }

    #[test]
    fn test_scaled_vec2u() {
        let vector = Vec2U::new(4, 3);
        let scaled = vector.scaled(2);

        assert_eq!(scaled, Vec2U::new(8, 6));
    }
}

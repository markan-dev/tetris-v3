use std::usize;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct YRange {
    pub min: i32,
    pub max: i32,
}

impl YRange {
    pub const fn new(initial: i32) -> Self {
        Self {
            min: initial,
            max: initial,
        }
    }

    pub const ZERO: Self = YRange { min: 0, max: 0 };
}

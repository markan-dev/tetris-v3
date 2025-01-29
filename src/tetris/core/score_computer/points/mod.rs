mod points_label;

pub use points_label::*;

#[derive(PartialEq, Eq, Debug)]
pub struct Points {
    pub label: PointsLabel,
    pub points: usize,
}

impl Points {
    #[must_use]
    pub const fn new(label: PointsLabel, points: usize) -> Self {
        Self { label, points }
    }
}

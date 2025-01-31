mod points_label;

pub use points_label::*;

#[derive(PartialEq, Eq, Debug)]
pub struct Points<T> {
    pub label: T,
    pub points: usize,
}

impl<T> Points<T> {
    #[must_use]
    pub const fn new(label: T, points: usize) -> Self {
        Self { label, points }
    }
}

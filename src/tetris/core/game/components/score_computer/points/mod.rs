#[derive(PartialEq, Eq, Debug)]
pub struct Points {
    pub label: &'static str,
    pub value: usize,
}

impl Points {
    #[must_use]
    pub const fn new(label: &'static str, value: usize) -> Self {
        Self { label, value }
    }
}

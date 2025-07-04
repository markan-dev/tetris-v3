#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Points {
    pub label: &'static str,
    pub value: u64,
}

impl Points {
    #[must_use]
    pub const fn new(label: &'static str, value: u64) -> Self {
        Self { label, value }
    }
}

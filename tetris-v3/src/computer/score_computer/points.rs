#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Points {
    pub label: &'static [u8],
    pub value: u64,
}

impl Points {
    #[must_use]
    pub const fn new(label: &'static [u8], value: u64) -> Self {
        Self { label, value }
    }
}

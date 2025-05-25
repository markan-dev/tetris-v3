#[derive(PartialEq, Eq, Debug)]
pub struct Points {
    pub label: &'static str,
    pub value: u32,
}

impl Points {
    #[must_use]
    pub const fn new(label: &'static str, value: u32) -> Self {
        Self { label, value }
    }
}

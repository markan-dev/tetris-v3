pub const trait Transparent {
    #[must_use]
    fn is_transparent(&self) -> bool;
}

impl const Transparent for bool {
    fn is_transparent(&self) -> bool {
        !self
    }
}

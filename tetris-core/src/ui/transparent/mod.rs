pub const trait Transparent {
    #[must_use]
    fn is_transparent(&self) -> bool;
}

const impl Transparent for Option<bool> {
    fn is_transparent(&self) -> bool {
        self.is_none()
    }
}

pub struct MatchingField<'a> {
    pub indices: &'a [usize],
    pub counter: usize,
}

impl<'a> MatchingField<'a> {
    #[must_use]
    pub const fn new(indices: &'a [usize]) -> Self {
        Self {
            indices,
            counter: 0,
        }
    }

    pub fn matches(&mut self) -> bool {
        let matches = self.indices.contains(&self.counter);
        self.counter += 1;
        !matches
    }
}

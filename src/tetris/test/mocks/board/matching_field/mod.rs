pub struct MatchingField<'a> {
    pub matching_indices: &'a [usize],
    pub counter: usize,
}

impl<'a> MatchingField<'a> {
    #[must_use]
    pub const fn new(matching_indices: &'a [usize]) -> Self {
        Self {
            matching_indices,
            counter: 0,
        }
    }

    pub fn matches(&mut self) -> bool {
        let matches = self.matching_indices.contains(&self.counter);
        self.counter += 1;
        matches
    }
}

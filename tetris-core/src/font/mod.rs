use const_for::const_for;

pub struct Font<V, const N: usize> {
    fields: [(char, V); N],
}

impl<V, const N: usize> Font<V, N> {
    pub const fn new(fields: [(char, V); N]) -> Self {
        Self { fields }
    }

    pub const fn get(&self, key: char) -> Option<&V> {
        const_for!(i in 0..self.fields.len() => {
            if key == self.fields[i].0 {
                return Some(&self.fields[i].1);
            }
        });
        None
    }
}

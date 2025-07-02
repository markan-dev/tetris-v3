use const_for::const_for;

use crate::features::bitmap::Bitmap;

pub struct Font<const X: usize, const Y: usize, const N: usize> {
    fields: [(char, Bitmap<X, Y>); N],
}

impl<const X: usize, const Y: usize, const N: usize> Font<X, Y, N> {
    #[must_use]
    pub const fn new(fields: [(char, Bitmap<X, Y>); N]) -> Self {
        Self { fields }
    }

    #[must_use]
    pub const fn get(&self, key: char) -> Option<&Bitmap<X, Y>> {
        const_for!(i in 0..self.fields.len() => {
            if key == self.fields[i].0 {
                return Some(&self.fields[i].1);
            }
        });
        None
    }
}

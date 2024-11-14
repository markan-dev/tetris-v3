use rand::{seq::SliceRandom, RngCore};

pub struct Bag<T>
where
    T: 'static,
{
    items: &'static [T],
    rng: Box<dyn RngCore>,
    indices: Vec<usize>,
    index: usize,
}

impl<T> Bag<T>
where
    T: Clone,
{
    pub fn new(items: &'static [T], rng: Box<dyn RngCore>) -> Self {
        Self {
            items,
            rng,
            indices: (0..items.len()).collect(),
            index: 0,
        }
    }

    pub fn next(&mut self) -> T {
        if self.index == 0 {
            self.indices.shuffle(&mut self.rng);
        }
        self.get_next()
    }

    fn get_next(&mut self) -> T {
        let item = self.items[self.indices[self.index]].clone();
        self.index = (self.index + 1) % self.items.len();
        item
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use rand::rngs::mock::StepRng;
    use std::fmt::Debug;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    const CHAR_ITEMS: [char; 7] = ['a', 'b', 'c', 'd', 'e', 'f', 'g'];
    const I32_ITEMS: [i32; 7] = [1, 2, 3, 4, 5, 6, 7];

    #[test_case(
        &CHAR_ITEMS,
        &['b', 'c', 'd', 'e', 'f', 'g', 'a', 'c'];
        "char items"
    )]
    #[test_case(
        &I32_ITEMS,
        &[2, 3, 4, 5, 6, 7, 1, 3];
        "i32 items"
    )]
    fn test_next<T>(items: &'static [T], expected_items: &[T])
    where
        T: Debug + Clone + PartialEq,
    {
        let rng = Box::new(StepRng::new(0, 0));
        let mut bag = Bag::new(items, rng);
        for item in expected_items {
            assert_eq!(bag.next(), *item);
        }
    }
}

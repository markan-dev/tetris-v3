use rand::RngCore;
use rand::seq::SliceRandom;

pub struct Bag<'a, T> {
    items: &'a [T],
    rng: Box<dyn RngCore>,
    indices: Vec<usize>,
    index: usize,
}

impl<'a, T> Bag<'a, T>
where
    T: Clone,
{
    pub fn new(items: &'a [T], rng: Box<dyn RngCore>) -> Self {
        Self {
            items,
            rng,
            indices: (0..items.len()).collect(),
            index: 0,
        }
    }

    pub fn get_next(&mut self) -> &T {
        if self.index == 0 {
            self.indices.shuffle(&mut self.rng);
        }
        self.next()
    }

    fn next(&mut self) -> &T {
        let item = &self.items[self.indices[self.index]];
        self.index = (self.index + 1) % self.items.len();
        item
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;
    use test_case::test_case;

    use super::*;

    #[test_case(
        &['a', 'b', 'c', 'd', 'e', 'f', 'g'],
        ['g', 'a', 'b', 'c', 'd', 'e', 'f', 'f'];
        "char items"
    )]
    #[test_case(
        &[1, 2, 3, 4, 5, 6, 7],
        [7, 1, 2, 3, 4, 5, 6, 6];
        "i32 items"
    )]
    fn test_next<T, const N: usize>(items: &[T], expected_items: [T; N])
    where
        T: Debug + Copy + PartialEq + Default,
    {
        let rng = Box::new(StepRng::new(0, 0));
        let mut bag = Bag::new(items, rng);

        let mut actual = [T::default(); N];
        actual.fill_with(|| *bag.get_next());

        assert_eq!(actual, expected_items);
    }
}

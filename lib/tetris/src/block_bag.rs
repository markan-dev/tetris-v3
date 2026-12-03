use core::array::from_fn;

use rand_core::Rng;
use tetris_core::block::{BlockBag, BlockId};

pub fn shuffle<T>(rng: &mut impl Rng, slice: &mut [T]) {
    let n = slice.len();
    for i in (1..n).rev() {
        let j = rng.next_u64() as usize % (i + 1);
        slice.swap(i, j);
    }
}

pub struct DefaultBlockBag<'a, const N: usize> {
    rng: &'a mut dyn Rng,
    ids: [usize; N],
    index: usize,
}

impl<'a, const N: usize> DefaultBlockBag<'a, N> {
    #[must_use]
    pub fn new(rng: &'a mut dyn Rng) -> Self {
        Self {
            rng,
            ids: from_fn(|i| i),
            index: 0,
        }
    }
}

impl<const N: usize> BlockBag for DefaultBlockBag<'_, N> {
    fn next(&mut self) -> BlockId {
        if self.index == 0 {
            shuffle(&mut self.rng, &mut self.ids);
        }
        let id = BlockId(self.ids[self.index]);
        self.index = (self.index + 1) % N;
        id
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use tetris_core::block::BlockId;

    use super::*;
    use crate::mocks::RngMock;

    #[test]
    fn test_next() {
        let expected = [
            BlockId(1),
            BlockId(2),
            BlockId(3),
            BlockId(4),
            BlockId(5),
            BlockId(6),
            BlockId(0),
        ];

        let mut rng = RngMock;
        let mut block_bag = DefaultBlockBag::<7>::new(&mut rng);

        let actual = from_fn(|_| block_bag.next());

        assert_eq!(actual, expected);
    }
}

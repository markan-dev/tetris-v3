use core::array::from_fn;

use rand::Rng;
use rand::seq::SliceRandom;

use crate::block::{BlockBag, BlockId};

pub struct BlockBagImpl<'a, const N: usize> {
    rng: &'a mut dyn Rng,
    ids: [usize; N],
    index: usize,
}

impl<'a, const N: usize> BlockBagImpl<'a, N> {
    #[must_use]
    pub fn new(rng: &'a mut dyn Rng) -> Self {
        Self {
            rng,
            ids: from_fn(|i| i),
            index: 0,
        }
    }
}

impl<const N: usize> BlockBag for BlockBagImpl<'_, N> {
    fn next(&mut self) -> BlockId {
        if self.index == 0 {
            self.ids.shuffle(&mut self.rng);
        }
        let id = BlockId(self.ids[self.index]);
        self.index = (self.index + 1) % N;
        id
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::backend::mocks::RngMock;
    use crate::block::BlockId;

    #[test]
    fn test_next() {
        let expected = [
            BlockId(6),
            BlockId(0),
            BlockId(1),
            BlockId(2),
            BlockId(3),
            BlockId(4),
            BlockId(5),
        ];

        let mut rng = RngMock;
        let mut block_bag = BlockBagImpl::<7>::new(&mut rng);

        let actual = from_fn(|_| block_bag.next());

        assert_eq!(actual, expected);
    }
}

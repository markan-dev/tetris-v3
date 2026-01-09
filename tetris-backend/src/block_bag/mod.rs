use rand::RngCore;
use rand::prelude::SliceRandom;
use tetris_core::game::block::{BlockBag, BlockId};
use tetris_core::utils;

pub struct BlockBagImpl<'a, const N: usize> {
    rng: &'a mut dyn RngCore,
    ids: [usize; N],
    index: usize,
}

impl<'a, const N: usize> BlockBagImpl<'a, N> {
    #[must_use]
    pub fn new(rng: &'a mut dyn RngCore) -> Self {
        Self {
            rng,
            ids: utils::indices(),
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
    use tetris_core::game::block::BlockId;
    use tetris_core::mocks::RngMock;

    use super::*;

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

        let actual = utils::from_fn(|| block_bag.next());

        assert_eq!(actual, expected);
    }
}

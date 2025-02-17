use rand::RngCore;
use rand::seq::SliceRandom;

use super::BlocksBag;
use crate::core::game::block::BlockId;

pub struct BlocksBagImpl<const N: usize> {
    block_ids: [BlockId; N],
    rng: Box<dyn RngCore>,
    index: usize,
}

impl<const N: usize> BlocksBagImpl<N> {
    #[must_use]
    pub fn new(block_ids: [BlockId; N], rng: Box<dyn RngCore>) -> Self {
        Self {
            block_ids,
            rng,
            index: 0,
        }
    }

    fn get_next(&mut self) -> BlockId {
        let item = &self.block_ids[self.index];
        self.index = (self.index + 1) % self.block_ids.len();
        *item
    }
}

impl<const N: usize> BlocksBag for BlocksBagImpl<N> {
    fn next(&mut self) -> BlockId {
        if self.index == 0 {
            self.block_ids.shuffle(&mut self.rng);
        }
        self.get_next()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    use super::*;

    #[test]
    fn test_next() {
        let block_ids = [
            BlockId(0),
            BlockId(1),
            BlockId(2),
            BlockId(3),
            BlockId(4),
            BlockId(5),
            BlockId(6),
        ];

        let expected = [
            BlockId(6),
            BlockId(0),
            BlockId(1),
            BlockId(2),
            BlockId(3),
            BlockId(4),
            BlockId(5),
        ];

        let rng = Box::new(StepRng::new(0, 0));
        let mut bag = BlocksBagImpl::new(block_ids, rng);

        let mut actual = [BlockId::default(); 7];
        actual.fill_with(|| bag.next());

        assert_eq!(actual, expected);
    }
}

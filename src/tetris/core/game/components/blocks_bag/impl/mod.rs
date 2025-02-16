use rand::RngCore;
use rand::seq::SliceRandom;

use crate::core::game::block::BlockName;

use super::BlocksBag;

pub struct BlocksBagImpl<const N: usize> {
    block_names: [BlockName; N],
    rng: Box<dyn RngCore>,
    index: usize,
}

impl<const N: usize> BlocksBagImpl<N> {
    #[must_use]
    pub fn new(block_names: [BlockName; N], rng: Box<dyn RngCore>) -> Self {
        Self {
            block_names,
            rng,
            index: 0,
        }
    }

    fn get_next(&mut self) -> BlockName {
        let item = &self.block_names[self.index];
        self.index = (self.index + 1) % self.block_names.len();
        *item
    }
}

impl<const N: usize> BlocksBag for BlocksBagImpl<N> {
    fn next(&mut self) -> BlockName {
        if self.index == 0 {
            self.block_names.shuffle(&mut self.rng);
        }
        self.get_next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    #[test]
    fn test_next() {
        let block_names = [
            BlockName::I,
            BlockName::J,
            BlockName::L,
            BlockName::O,
            BlockName::Z,
            BlockName::S,
            BlockName::T,
        ];

        let expected = [
            BlockName::T,
            BlockName::I,
            BlockName::J,
            BlockName::L,
            BlockName::O,
            BlockName::Z,
            BlockName::S,
        ];

        let rng = Box::new(StepRng::new(0, 0));
        let mut bag = BlocksBagImpl::new(block_names, rng);

        let mut actual = [BlockName::default(); 7];
        actual.fill_with(|| bag.next());

        assert_eq!(actual, expected);
    }
}

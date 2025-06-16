use rand::RngCore;
use rand::seq::SliceRandom;

use crate::core::BlocksBag;
use crate::core::block::BlockId;

pub struct BlocksBagImpl<'a, 'b, const N: usize> {
    block_ids: &'a [BlockId; N],
    rng: &'b mut dyn RngCore,
    indicies: [usize; N],
    index: usize,
}

impl<'a, 'b, const N: usize> BlocksBagImpl<'a, 'b, N> {
    #[must_use]
    pub fn new(block_ids: &'a [BlockId; N], rng: &'b mut dyn RngCore) -> Self {
        let mut i = 0;
        let indicies = [(); N].map(move |()| {
            let elem = i;
            i += 1;
            elem
        });

        Self {
            block_ids,
            rng,
            indicies,
            index: 0,
        }
    }
}

impl<const N: usize> BlocksBag for BlocksBagImpl<'_, '_, N> {
    fn next(&mut self) -> BlockId {
        if self.index == 0 {
            self.indicies.shuffle(&mut self.rng);
        }
        let item_index = self.indicies[self.index];
        self.index = (self.index + 1) % self.block_ids.len();
        self.block_ids[item_index]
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

        let mut rng = StepRng::new(0, 0);
        let mut bag = BlocksBagImpl::new(&block_ids, &mut rng);

        let actual = [(); 7].map(|()| bag.next());

        assert_eq!(actual, expected);
    }
}

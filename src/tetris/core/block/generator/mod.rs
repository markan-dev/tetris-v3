use rand::RngCore;

use super::name::BlockName;
use crate::tetris::core::bag::Bag;

pub struct BlockGenerator<'a, const N: usize> {
    queue: [BlockName; N],
    bag: Bag<'a, BlockName>,
}

impl<'a, const N: usize> BlockGenerator<'a, N> {
    #[must_use]
    pub fn new(names: &'a [BlockName], rng: Box<dyn RngCore>) -> Self {
        let mut generator = Self {
            queue: [BlockName::default(); N],
            bag: Bag::new(names, rng),
        };
        generator.fill_queue();
        generator
    }

    pub fn next_block(&mut self) -> BlockName {
        if N == 0 {
            return *self.bag.get_next();
        }
        let name = *self.queue.first().unwrap();
        self.queue.rotate_left(1);
        *self.queue.last_mut().unwrap() = *self.bag.get_next();
        name
    }

    #[must_use]
    pub const fn get_queue(&self) -> &[BlockName; N] {
        &self.queue
    }

    fn fill_queue(&mut self) {
        self.queue.fill_with(|| *self.bag.get_next());
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rand::rngs::mock::StepRng;

    use super::*;

    #[test]
    fn test_next() {
        let rng: Box<dyn RngCore> = Box::new(StepRng::new(0, 0));
        let mut block_generator = BlockGenerator::<3>::new(
            &[BlockName::I, BlockName::O, BlockName::J],
            rng,
        );

        let expected_next = BlockName::O;
        let expected_queue = &[BlockName::J, BlockName::I, BlockName::J];

        assert_eq!(block_generator.next_block(), expected_next);
        assert_eq!(block_generator.get_queue(), expected_queue);
    }
}

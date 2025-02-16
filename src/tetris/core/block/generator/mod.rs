mod bag;

pub use bag::*;

use super::name::BlockName;

pub struct BlockGenerator<const N: usize> {
    queue: [BlockName; N],
    bag: Box<dyn BlocksBag>,
}

impl<const N: usize> BlockGenerator<N> {
    #[must_use]
    pub fn new(bag: Box<dyn BlocksBag>) -> Self {
        let mut generator = Self {
            queue: [BlockName::default(); N],
            bag,
        };
        generator.queue.fill_with(|| generator.bag.next());
        generator
    }

    pub fn next_name(&mut self) -> BlockName {
        if N == 0 {
            return self.bag.next();
        }
        let name = *self.queue.first().unwrap();
        self.queue.rotate_left(1);
        *self.queue.last_mut().unwrap() = self.bag.next();
        name
    }

    #[must_use]
    pub const fn get_queue(&self) -> &[BlockName; N] {
        &self.queue
    }
}

#[cfg(test)]
mod tests {
    use crate::test::mocks::BagMock;

    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_next() {
        let bag = BagMock::new(&[BlockName::I, BlockName::O, BlockName::T]);
        let mut block_generator = BlockGenerator::<0>::new(Box::new(bag));

        let expected = [BlockName::I, BlockName::O, BlockName::T];
        let mut actual = [BlockName::default(); 3];
        actual.fill_with(|| block_generator.next_name());

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_get_queue() {
        let bag = BagMock::new(&[BlockName::Z, BlockName::S, BlockName::O]);
        let block_generator = BlockGenerator::<2>::new(Box::new(bag));

        assert_eq!(block_generator.get_queue(), &[BlockName::Z, BlockName::S]);
    }
}

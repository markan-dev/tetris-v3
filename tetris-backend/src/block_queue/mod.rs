use tetris_core::game::block::{BlockBag, BlockId, BlockQueue};

#[derive(Clone, Debug)]
pub struct BlockQueueImpl<const N: usize>;

impl<const N: usize> BlockQueue<N> for BlockQueueImpl<N> {
    fn shift(&self, buf: &mut [BlockId; N], bag: &mut dyn BlockBag) -> BlockId {
        let random_id = bag.next();
        if N == 0 {
            return random_id;
        }
        let next = buf[0];
        buf.rotate_left(1);
        buf[N - 1] = random_id;
        next
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use tetris_core::mocks::BlockBagMock;
    use tetris_core::utils;

    use super::*;

    #[test]
    fn test_shift() {
        let mut block_bag = BlockBagMock::new(2);
        let mut queue = utils::indices::<3>().map(BlockId);

        let next = BlockQueueImpl.shift(&mut queue, &mut block_bag);
        assert_eq!(next, BlockId(0));
        assert_eq!(queue, [BlockId(1), BlockId(2), BlockId(0)]);

        let next = BlockQueueImpl.shift(&mut queue, &mut block_bag);
        assert_eq!(next, BlockId(1));
        assert_eq!(queue, [BlockId(2), BlockId(0), BlockId(1)]);
    }
}

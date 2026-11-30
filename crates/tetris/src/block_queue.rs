use tetris_core::block::{BlockId, BlockQueue};

#[derive(Clone, Debug)]
pub struct DefaultBlockQueue<const N: usize>;

impl<const N: usize> BlockQueue<N> for DefaultBlockQueue<N> {
    fn shift(&self, buf: &mut [BlockId; N], id: BlockId) -> BlockId {
        if N == 0 {
            return id;
        }
        let next = buf[0];
        buf.rotate_left(1);
        buf[N - 1] = id;
        next
    }
}

#[cfg(test)]
mod tests {
    use core::array::from_fn;

    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_shift() {
        let mut queue = from_fn(BlockId);

        let next = DefaultBlockQueue.shift(&mut queue, BlockId(0));
        assert_eq!(next, BlockId(0));
        assert_eq!(queue, [BlockId(1), BlockId(2), BlockId(0)]);

        let next = DefaultBlockQueue.shift(&mut queue, BlockId(6));
        assert_eq!(next, BlockId(1));
        assert_eq!(queue, [BlockId(2), BlockId(0), BlockId(6)]);
    }
}

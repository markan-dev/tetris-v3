use crate::app::game::block::{BlockId, BlocksBag};
use crate::utils;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockQueue<const N: usize> {
    buf: [BlockId; N],
}

impl<const N: usize> BlockQueue<N> {
    #[must_use]
    pub fn new(blocks_bag: &mut dyn BlocksBag) -> Self {
        Self {
            buf: utils::from_fn(|| blocks_bag.next()),
        }
    }

    pub fn shift(&mut self, new: BlockId) -> BlockId {
        if N == 0 {
            return new;
        }
        let next = self.buf[0];
        self.buf[0] = new;
        self.buf.rotate_left(1);
        next
    }
}

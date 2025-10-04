use crate::app::game::block::{BlockId, BlocksBag};
use crate::utils;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockQueue<const N: usize> {
    buf: [BlockId; N],
}

impl<const N: usize> BlockQueue<N> {
    #[must_use]
    pub fn new(bag: &mut dyn BlocksBag) -> Self {
        Self {
            buf: utils::from_fn(|| bag.next()),
        }
    }

    pub fn shift(&mut self, bag: &mut dyn BlocksBag) -> BlockId {
        if N == 0 {
            return bag.next();
        }
        let next = self.buf[0];
        self.buf[0] = bag.next();
        self.buf.rotate_left(1);
        next
    }
}

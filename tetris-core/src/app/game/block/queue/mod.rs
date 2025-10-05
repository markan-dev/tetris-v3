use crate::app::game::block::{BlockId, BlocksBag};

pub trait BlockQueue<const N: usize> {
    #[must_use]
    fn shift(&self, buf: &mut [BlockId; N], bag: &mut dyn BlocksBag)
    -> BlockId;
}

#[derive(Clone, Debug)]
pub struct BlockQueueImpl<const N: usize>;

impl<const N: usize> BlockQueue<N> for BlockQueueImpl<N> {
    fn shift(
        &self,
        buf: &mut [BlockId; N],
        bag: &mut dyn BlocksBag,
    ) -> BlockId {
        if N == 0 {
            return bag.next();
        }
        let next = buf[0];
        buf[0] = bag.next();
        buf.rotate_left(1);
        next
    }
}

use crate::app::game::block::{BlockBag, BlockId};

pub trait BlockQueue<const N: usize> {
    #[must_use]
    fn shift(&self, buf: &mut [BlockId; N], bag: &mut dyn BlockBag) -> BlockId;
}

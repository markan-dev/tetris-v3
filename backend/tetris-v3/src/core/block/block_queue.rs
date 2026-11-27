use crate::core::block::BlockId;

pub trait BlockQueue<const N: usize> {
    #[must_use]
    fn shift(&self, buf: &mut [BlockId; N], id: BlockId) -> BlockId;
}

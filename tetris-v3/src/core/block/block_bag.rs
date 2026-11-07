use crate::core::block::BlockId;

pub trait BlockBag {
    #[must_use]
    fn next(&mut self) -> BlockId;
}

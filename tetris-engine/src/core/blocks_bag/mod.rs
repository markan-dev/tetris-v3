use crate::core::block::BlockId;

pub trait BlocksBag {
    fn next(&mut self) -> BlockId;
}

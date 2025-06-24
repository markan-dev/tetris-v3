use crate::block::BlockId;

pub trait BlocksBag {
    fn next(&mut self) -> BlockId;
}

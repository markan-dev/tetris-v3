use crate::game::block::BlockId;

pub trait BlockBag {
    fn next(&mut self) -> BlockId;
}

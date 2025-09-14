use crate::app::game::block::BlockId;

pub trait BlocksBag {
    fn next(&mut self) -> BlockId;
}

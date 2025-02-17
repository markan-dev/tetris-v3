mod r#impl;

pub use r#impl::*;

use crate::core::game::block::BlockId;

pub trait BlocksBag {
    fn next(&mut self) -> BlockId;
}

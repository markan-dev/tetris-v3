mod r#impl;

pub use r#impl::*;

use crate::core::block::BlockId;

pub trait BlocksBag {
    fn next(&mut self) -> BlockId;
}

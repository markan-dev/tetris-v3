mod r#impl;

pub use r#impl::*;

use crate::core::block::BlockName;

pub trait BlocksBag {
    fn next(&mut self) -> BlockName;
}

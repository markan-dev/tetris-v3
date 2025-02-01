mod r#impl;

use std::hash::Hash;

pub use r#impl::*;

pub trait InputReader {
    type KeyId: Hash + Eq + Copy;

    fn get_char(&mut self) -> Option<Self::KeyId>;
}

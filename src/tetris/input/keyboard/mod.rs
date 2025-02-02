mod r#impl;

use std::hash::Hash;

pub use r#impl::*;

pub trait Keyboard {
    type KeyId: Hash + Eq + Copy;

    fn get_pressed_key(&mut self) -> Option<Self::KeyId>;
}

mod r#impl;

use std::hash::Hash;

pub use r#impl::*;

use super::input_action_id::InputActionId;

pub trait Controls {
    type KeyId: Hash + Eq + Copy;
    fn get_action(&self, key_id: Option<Self::KeyId>)
    -> Option<&InputActionId>;
}

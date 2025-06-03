mod config;
mod r#impl;

use std::hash::Hash;

pub use config::*;
pub use r#impl::*;

use super::input_action_id::InputActionId;

pub trait Controls {
    type KeyId: Hash + Eq + Copy;
    fn action(&self, key_id: Option<Self::KeyId>) -> Option<&InputActionId>;
}

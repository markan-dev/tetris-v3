use std::hash::Hash;

use crate::input::{Controls, action::InputAction};

pub struct ControlsMock<KeyId: Hash + Eq + Copy> {
    _id: KeyId,
}

impl<KeyId: Hash + Eq + Copy> ControlsMock<KeyId> {
    #[must_use]
    pub const fn new(id: KeyId) -> Self {
        Self { _id: id }
    }
}

impl<KeyId: Hash + Eq + Copy> Controls for ControlsMock<KeyId> {
    type KeyId = KeyId;

    fn get_action(&self, _key_id: Option<Self::KeyId>) -> Option<&InputAction> {
        None
    }
}

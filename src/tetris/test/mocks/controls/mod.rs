use std::hash::Hash;

use crate::input::Controls;
use crate::input::input_action_id::InputActionId;

pub struct ControlsMock<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    _id: KeyId,
}

impl<KeyId> ControlsMock<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    #[must_use]
    pub const fn new(id: KeyId) -> Self {
        Self { _id: id }
    }
}

impl<KeyId> Controls for ControlsMock<KeyId>
where
    KeyId: Hash + Eq + Copy,
{
    type KeyId = KeyId;

    fn get_action(
        &self,
        _key_id: Option<Self::KeyId>,
    ) -> Option<&InputActionId> {
        None
    }
}

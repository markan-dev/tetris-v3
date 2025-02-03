use std::hash::Hash;

use crate::input::Keyboard;

pub struct KeyboardMock<const N: usize, KeyId: Hash + Eq + Copy> {
    key_ids: [KeyId; N],
    index: usize,
    exit_key_id: KeyId,
}

impl<const N: usize, KeyId: Hash + Eq + Copy> KeyboardMock<N, KeyId> {
    #[must_use]
    pub const fn new(key_ids: [KeyId; N], exit_key_id: KeyId) -> Self {
        Self {
            key_ids,
            index: 0,
            exit_key_id,
        }
    }
}

impl<const N: usize, KeyId: Hash + Eq + Copy> Keyboard
    for KeyboardMock<N, KeyId>
{
    type KeyId = KeyId;

    fn get_pressed_key(&mut self) -> Option<Self::KeyId> {
        let key = self.key_ids.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.exit_key_id)
    }
}

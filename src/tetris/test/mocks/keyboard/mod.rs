use crate::input::Keyboard;

pub struct KeyboardMock<const N: usize> {
    key_ids: [i32; N],
    index: usize,
    exit_key_id: i32,
}

impl<const N: usize> KeyboardMock<N> {
    #[must_use]
    pub const fn new(key_ids: [i32; N], exit_key_id: i32) -> Self {
        Self {
            key_ids,
            index: 0,
            exit_key_id,
        }
    }
}

impl<const N: usize> Keyboard for KeyboardMock<N> {
    type KeyId = i32;

    fn get_pressed_key(&mut self) -> Option<Self::KeyId> {
        let key = self.key_ids.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.exit_key_id)
    }
}

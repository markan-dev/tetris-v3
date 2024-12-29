use crate::tetris::input::reader::InputReader;

pub struct InputReaderMock<const N: usize> {
    key_ids: [i32; N],
    index: usize,
    exit_key_id: i32,
}

impl<const N: usize> InputReaderMock<N> {
    pub fn new(key_ids: [i32; N], exit_key_id: i32) -> Self {
        Self {
            key_ids,
            index: 0,
            exit_key_id,
        }
    }
}

impl<const N: usize> InputReader<i32> for InputReaderMock<N> {
    fn get_char(&mut self) -> Option<i32> {
        let key = self.key_ids.get(self.index);
        if key.is_some() {
            self.index += 1;
            return key.copied();
        }
        Some(self.exit_key_id)
    }
}

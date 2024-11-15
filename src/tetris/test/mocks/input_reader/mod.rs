use std::{slice::Iter, usize};

use crate::tetris::InputReader;

pub struct InputReaderMock<const N: usize> {
    key_codes: [i32; N],
    index: usize,
    exit_key_code: i32,
}

impl<const N: usize> InputReaderMock<N> {
    pub fn new(key_codes: [i32; N], exit_key_code: i32) -> Self {
        Self {
            key_codes: key_codes,
            index: 0,
            exit_key_code,
        }
    }
}

impl<const N: usize> InputReader<i32> for InputReaderMock<N> {
    fn get_char(&mut self) -> Option<i32> {
        if let Some(char) = self.key_codes.get(self.index) {
            self.index += 1;
            Some(*char)
        } else {
            Some(self.exit_key_code)
        }
    }
}

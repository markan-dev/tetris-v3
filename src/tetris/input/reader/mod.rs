use std::hash::Hash;

pub(crate) mod r#impl;

pub trait InputReader<T>
where
    T: Hash + Eq + Copy,
{
    fn get_char(&mut self) -> Option<T>;
}

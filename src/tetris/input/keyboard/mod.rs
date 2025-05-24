mod console_impl;

pub use console_impl::*;

pub trait Keyboard {
    type Action;

    fn action(&mut self) -> Option<Self::Action>;
}

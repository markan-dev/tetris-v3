mod r#impl;

pub use r#impl::*;

pub trait Keyboard {
    type Action;

    fn action(&mut self) -> Option<Self::Action>;
}

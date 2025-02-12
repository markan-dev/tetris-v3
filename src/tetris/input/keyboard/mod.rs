mod r#impl;

pub use r#impl::*;

pub trait Keyboard {
    type Action;

    fn get_input_action(&mut self) -> Option<Self::Action>;
}

pub(crate) use action::*;
pub(crate) use input_keys::*;
pub(crate) use mock::*;
pub(crate) use r#impl::*;

mod action;
mod r#impl;
mod input_keys;
mod mock;

pub trait Controller {
    fn get_input_action(&self) -> Option<Action>;
}

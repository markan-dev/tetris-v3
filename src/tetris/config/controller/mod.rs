use std::hash::Hash;

use crate::input::Controls;

pub struct ControllerConfig<KeyId: Hash + Eq + Copy> {
    pub input_keys: Controls<KeyId>,
}

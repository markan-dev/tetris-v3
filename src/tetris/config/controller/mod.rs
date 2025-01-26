use crate::input::map::controls::{Controls, KeyId};

pub struct ControllerConfig<T: KeyId> {
    pub input_keys: Controls<T>,
}

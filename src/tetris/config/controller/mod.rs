use crate::tetris::InputKeys;

use super::TimerConfig;

pub struct ControllerConfig<T> {
    pub input_keys: InputKeys<T>,
    pub timer: TimerConfig,
}

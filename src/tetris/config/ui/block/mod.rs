mod hold;

pub use hold::*;

pub struct UiBlockConfig {
    pub cube_size: u32,
    pub hold: UiHoldBlockConfig,
}

use tetris_core::math::Vec2U;

#[derive(Clone, Debug)]
pub struct UiBoardConfig {
    pub position: Vec2U,
    pub cube_size: usize,
}

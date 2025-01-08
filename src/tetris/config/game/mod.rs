use crate::tetris::core::block::name::BlockName;
use crate::tetris::core::block::points::BlockPoints;
use crate::tetris::core::vector2i::Vector2I;

pub struct GameConfig<const S: usize, const N: usize> {
    pub block_names: [BlockName; N],
    pub block_points: BlockPoints<S, N>,
    pub initial_block_position: Vector2I,
    pub board_offset: u16,
}

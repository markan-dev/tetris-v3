use crate::app::game::block::BlockId;
use crate::math::Vec2I;

#[derive(Clone, Debug)]
pub enum BlockChange {
    Id(BlockId),
    Pos(Vec2I),
    Rotation(usize),
}

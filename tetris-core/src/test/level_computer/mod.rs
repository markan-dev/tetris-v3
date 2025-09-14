use crate::app::game::LevelComputer;

pub struct LevelComputerMock;

impl LevelComputer for LevelComputerMock {
    fn compute(&mut self, _lines: u8) -> u64 {
        0
    }
}

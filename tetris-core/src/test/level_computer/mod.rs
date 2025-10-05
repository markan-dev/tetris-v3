use crate::game::LevelComputer;

pub struct LevelComputerMock;

impl LevelComputer for LevelComputerMock {
    fn compute(&self, _lines: u64) -> u64 {
        0
    }
}

use crate::tetris::Ui;

pub struct ConsoleUiImpl {}

impl ConsoleUiImpl {
    pub fn new() -> Self {
        Self {}
    }
}

impl Ui for ConsoleUiImpl {}

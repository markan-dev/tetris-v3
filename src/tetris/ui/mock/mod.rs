use super::Ui;

pub struct UiMock {}

impl UiMock {
    pub fn new() -> Self {
        UiMock {}
    }
}

impl Ui for UiMock {}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InputActionId {
    Game(&'static str),
    State(&'static str),
    Quit,
}

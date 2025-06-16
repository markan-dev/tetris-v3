pub trait Keyboard {
    type Action;

    fn action(&mut self) -> Option<Self::Action>;
}

pub fn from_fn<T, const N: usize>(mut fun: impl FnMut() -> T) -> [T; N] {
    [(); N].map(|()| fun())
}

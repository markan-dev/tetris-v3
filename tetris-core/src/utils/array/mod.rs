#[must_use]
pub fn from_fn<T, const N: usize>(mut fun: impl FnMut() -> T) -> [T; N] {
    [(); _].map(|()| fun())
}

#[must_use]
pub fn indices<const N: usize>() -> [usize; N] {
    let mut i = 0;
    from_fn(move || {
        let index = i;
        i += 1;
        index
    })
}

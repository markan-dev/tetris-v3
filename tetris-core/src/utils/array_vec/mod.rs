use arrayvec::ArrayVec;

pub fn vec<T, const C: usize>(
    items: impl IntoIterator<Item = T>,
) -> ArrayVec<T, C> {
    let mut vec = ArrayVec::new();
    vec.extend(items);
    vec
}

use super::Bag;

pub struct BagMock<T>
where
    T: 'static,
{
    items: &'static [T],
    index: usize,
}

impl<T> BagMock<T>
where
    T: Clone,
{
    pub fn new(items: &'static [T]) -> Self {
        Self { items, index: 0 }
    }
}

impl<T> Bag<T> for BagMock<T>
where
    T: Clone,
{
    fn next(&mut self) -> T {
        let item = self.items[self.index].clone();
        self.index = (self.index + 1) % self.items.len();
        item
    }
}

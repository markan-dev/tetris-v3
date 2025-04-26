use std::cell::RefCell;

pub struct GetterMock<T> {
    values: RefCell<Vec<T>>,
}

impl<T> GetterMock<T>
where
    T: Default,
{
    #[must_use]
    pub fn new<const N: usize>(values: [T; N]) -> Self {
        Self {
            values: RefCell::new(values.into_iter().rev().collect()),
        }
    }

    pub fn get(&self) -> T {
        if self.values.borrow().is_empty() {
            T::default()
        } else {
            let mut field = self.values.borrow_mut();
            field.pop().unwrap_or_default()
        }
    }
}

use std::cell::RefCell;

pub type GetterMock<T> = RefCell<Vec<T>>;

pub fn create_getter_mock<T, const N: usize>(values: [T; N]) -> GetterMock<T>
where
    T: Clone,
{
    RefCell::new(values.into_iter().rev().collect())
}

pub fn get_value<T>(getter_mock: &GetterMock<T>) -> T
where
    T: Default + Clone,
{
    if getter_mock.borrow().is_empty() {
        Default::default()
    } else {
        let mut field = getter_mock.borrow_mut();
        field.pop().unwrap()
    }
}

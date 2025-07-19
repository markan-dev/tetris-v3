use core::ops::Deref;

#[derive(Debug, Clone, Eq)]
pub struct Observable<T> {
    value: T,
    changed: bool,
}

impl<T> PartialEq for Observable<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Observable<T> {
    pub const fn new(value: T) -> Self {
        Self {
            value,
            changed: true,
        }
    }

    pub const fn changed(&self) -> bool {
        self.changed
    }

    pub const fn get(&self) -> &T {
        &self.value
    }

    pub const fn get_mut(&mut self) -> &mut T {
        self.changed = true;
        &mut self.value
    }

    pub fn set(&mut self, value: T) {
        self.value = value;
        self.changed = true;
    }

    pub const fn reset(&mut self) {
        self.changed = false;
    }
}

impl<T> Default for Observable<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> Deref for Observable<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> From<T> for Observable<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

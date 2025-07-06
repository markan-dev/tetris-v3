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

    pub fn obeserve(&mut self) -> Option<&T> {
        let value = self.changed.then_some(&self.value);
        self.changed = false;
        value
    }

    pub const fn get(&mut self) -> &T {
        &self.value
    }

    pub fn set(&mut self, value: T) {
        self.value = value;
        self.changed = true;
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

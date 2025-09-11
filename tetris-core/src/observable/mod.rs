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

    pub fn set(&mut self, value: T) {
        self.value = value;
        self.changed = true;
    }

    pub fn modify(&mut self, action: impl Fn(&mut T)) {
        action(&mut self.value);
        self.changed = true;
    }

    pub const fn reset(&mut self) {
        self.changed = false;
    }
}

impl<T> Observable<T>
where
    T: Copy,
{
    pub const fn get(&self) -> T {
        self.value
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

impl<T> AsRef<T> for Observable<T> {
    fn as_ref(&self) -> &T {
        &self.value
    }
}

impl<T> From<T> for Observable<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

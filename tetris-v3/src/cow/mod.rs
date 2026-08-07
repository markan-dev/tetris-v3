use core::ops::Deref;

#[derive(Debug, Clone)]
pub enum Cow<'a, T> {
    Borrowed(&'a T),
    Owned(T),
}

impl<T> Cow<'_, T>
where
    T: Clone,
{
    #[must_use]
    pub fn into_owned(self) -> T {
        match self {
            Cow::Borrowed(borrowed) => borrowed.clone(),
            Cow::Owned(owned) => owned,
        }
    }

    #[must_use]
    pub fn to_mut(&mut self) -> &mut T {
        match *self {
            Cow::Borrowed(borrowed) => {
                *self = Self::Owned(borrowed.clone());
                self.to_mut()
            }
            Cow::Owned(ref mut owned) => owned,
        }
    }
}

impl<T> Deref for Cow<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(borrowed) => borrowed,
            Self::Owned(owned) => owned,
        }
    }
}

impl<T> Default for Cow<'_, T>
where
    T: Default,
{
    fn default() -> Self {
        Self::Owned(T::default())
    }
}

impl<'a, T> From<&'a T> for Cow<'a, T> {
    fn from(value: &'a T) -> Self {
        Self::Borrowed(value)
    }
}

impl<T> From<T> for Cow<'_, T> {
    fn from(value: T) -> Self {
        Self::Owned(value)
    }
}

use core::marker::Destruct;

use const_for::const_for;

use crate::core::math::Point;

pub const trait Translate {
    #[must_use]
    fn translated(self, offset: Point) -> Self;
}

const impl<T, const N: usize> Translate for [T; N]
where
    T: const Translate + const Destruct + const Clone,
{
    fn translated(mut self, offset: Point) -> Self {
        const_for!(i in 0..N => {
            self[i] = self[i].clone().translated(offset);
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;
    use crate::points;
    #[test]
    fn test_translated() {
        let list = points![(1, 2), (3, 4), (5, 6)];
        let translated = list.translated(Point::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }
}

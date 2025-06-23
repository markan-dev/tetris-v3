pub struct RangeUsize(pub usize, pub usize);

impl RangeUsize {
    pub const fn next(&mut self) -> Option<usize> {
        if self.0 < self.1 {
            let result = Some(self.0);
            self.0 += 1;
            return result;
        }
        None
    }
}

pub struct RangeI16(pub i16, pub i16);

impl RangeI16 {
    pub const fn next(&mut self) -> Option<i16> {
        if self.0 < self.1 {
            let result = Some(self.0);
            self.0 += 1;
            return result;
        }
        None
    }
}

#[must_use]
pub const fn min_i16(a: i16, b: i16) -> i16 {
    if a < b { a } else { b }
}

#[must_use]
pub const fn max_i16(a: i16, b: i16) -> i16 {
    if a > b { a } else { b }
}

#[must_use]
pub const fn min_usize(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}

#[must_use]
pub const fn max_usize(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test]
    fn test_range_usize() {
        let mut range = RangeUsize(2, 4);
        let actual = [(); 4].map(|()| range.next());
        let expected = [Some(2), Some(3), None, None];

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_range_i16() {
        let mut range = RangeI16(-2, 1);
        let actual = [(); 5].map(|()| range.next());
        let expected = [Some(-2), Some(-1), Some(0), None, None];

        assert_eq!(actual, expected);
    }

    #[test_case(1, 2, 1)]
    #[test_case(2, 1, 1)]
    #[test_case(-1, 0, -1)]
    #[test_case(0, -1, -1)]
    pub fn test_min_i16(a: i16, b: i16, min: i16) {
        assert_eq!(min_i16(a, b), min);
    }

    #[test_case(1, 2, 2)]
    #[test_case(2, 1, 2)]
    #[test_case(-1, 0, 0)]
    #[test_case(0, -1, 0)]
    pub fn test_max_i16(a: i16, b: i16, max: i16) {
        assert_eq!(max_i16(a, b), max);
    }

    #[test_case(1, 2, 1)]
    #[test_case(2, 1, 1)]
    pub fn test_min_usize(a: usize, b: usize, min: usize) {
        assert_eq!(min_usize(a, b), min);
    }

    #[test_case(1, 2, 2)]
    #[test_case(2, 1, 2)]
    pub fn test_max_usize(a: usize, b: usize, max: usize) {
        assert_eq!(max_usize(a, b), max);
    }
}

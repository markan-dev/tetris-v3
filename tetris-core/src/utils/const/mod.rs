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

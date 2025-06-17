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

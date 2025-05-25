use super::Vec2I;

#[macro_export]
macro_rules! points {
    ( $( ($x:expr, $y:expr) ),* ) => {
        [$( Vec2I::new($x, $y) ),*]
    };
}

#[must_use]
pub const fn rotate<const N: usize>(
    points: &[Vec2I; N],
    offset: Vec2I,
) -> [Vec2I; N] {
    let mut rotated = [Vec2I::ZERO; N];
    let mut i = 0;
    while i < N {
        rotated[i] = points[i].rotated(offset);
        i += 1;
    }
    rotated
}

pub trait Translate {
    #[must_use]
    fn translated(self, position: Vec2I) -> Self;
}

impl<const N: usize> Translate for [Vec2I; N] {
    fn translated(self, position: Vec2I) -> Self {
        self.map(|p| p + position)
    }
}

impl Translate for Vec<Vec2I> {
    fn translated(self, position: Vec2I) -> Self {
        self.into_iter().map(|p| p + position).collect()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_points() {
        let points = points![(1, 2), (3, 4), (5, 6)];

        let expected = [Vec2I::new(1, 2), Vec2I::new(3, 4), Vec2I::new(5, 6)];
        assert_eq!(points, expected);
    }

    #[test]
    fn test_rotate() {
        let rotated_points =
            rotate(&points![(1, 2), (3, 4), (5, 6)], Vec2I::new(0, 1));

        let expected = points![(-2, 2), (-4, 4), (-6, 6)];

        assert_eq!(rotated_points, expected);
    }

    #[test]
    fn test_translate_list() {
        let list = points![(1, 2), (3, 4), (5, 6)];
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)];

        assert_eq!(translated, expected);
    }

    #[test]
    fn test_translate_vec() {
        let list = points![(1, 2), (3, 4), (5, 6)].to_vec();
        let translated = list.translated(Vec2I::new(3, 5));
        let expected = points![(4, 7), (6, 9), (8, 11)].to_vec();

        assert_eq!(translated, expected);
    }
}

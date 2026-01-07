#[macro_export]
macro_rules! bitmap {
    ( $( [$( $id:tt )+] )* ) => {
        $crate::features::ui::bitmap::Bitmap::from_buf(
            [$(
                [$(
                    bitmap!($id)
                ),+]
            ),*]
        )
    };
    ($id:expr) => {
        Some($crate::ui::ColorId($id))
    };
    (.) => {
        None
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::features::ui::bitmap::Bitmap;
    use crate::ui::ColorId;

    #[test]
    fn test_bitmap() {
        let bitmap = bitmap![
            [. . .]
            [. 2 .]
            [. 1 3]
            [. . .]
        ];

        let expected = Bitmap::from_buf([
            [None, None, None],
            [None, Some(ColorId(2)), None],
            [None, Some(ColorId(1)), Some(ColorId(3))],
            [None, None, None],
        ]);
        assert_eq!(bitmap, expected);
    }
}

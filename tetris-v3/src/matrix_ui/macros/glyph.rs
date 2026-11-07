#[macro_export]
macro_rules! glyph {
    ( $( [$( $id:tt )+] )+ ) => {
        $crate::matrix_ui::bitmap::Glyph::new(
            [$(
                [$(
                    glyph!($id)
                ),+]
            ),+]
        )
    };
    (0) => {
        Some(true)
    };
    (x) => {
        Some(false)
    };
    (.) => {
        None
    };
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::matrix_ui::bitmap::Glyph;

    #[test]
    fn test_glyph() {
        let glyph = glyph![
            [. . .]
            [0 x .]
            [. x 0]
        ];

        let expected = Glyph::new([
            [None, None, None],
            [Some(true), Some(false), None],
            [None, Some(false), Some(true)],
        ]);
        assert_eq!(glyph, expected);
    }
}

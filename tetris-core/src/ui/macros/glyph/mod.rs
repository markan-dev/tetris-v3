#[macro_export]
macro_rules! glyph {
    ( $( [$( $id:tt )+] )+ ) => {
        $crate::ui::bitmap::Glyph::new(
            [$(
                [$(
                    glyph!($id)
                ),+]
            ),+]
        )
    };
    (0) => {
        true
    };
    (.) => {
        false
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::ui::bitmap::Glyph;

    #[test]
    fn test_glyph() {
        let glyph = glyph![
            [. . .]
            [0 0 .]
            [. 0 0]
        ];

        let expected = Glyph::new([
            [false, false, false],
            [true, true, false],
            [false, true, true],
        ]);
        assert_eq!(glyph, expected);
    }
}

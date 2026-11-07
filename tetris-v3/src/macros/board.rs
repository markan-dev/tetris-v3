#[macro_export]
macro_rules! board {
    ( $( [$( $id:tt )+] )* ) => {
        [$(
            [$(
                board!($id)
            ),+]
        ),*]
    };
    ($id:expr) => {
        Some($crate::core::block::BlockId($id))
    };
    (.) => {
        None
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::core::block::BlockId;

    #[test]
    fn test_board() {
        let board = board![
            [3 . .]
            [. 1 2]
            [5 4 .]
        ];

        let expected = [
            [Some(BlockId(3)), None, None],
            [None, Some(BlockId(1)), Some(BlockId(2))],
            [Some(BlockId(5)), Some(BlockId(4)), None],
        ];
        assert_eq!(board, expected);
    }
}

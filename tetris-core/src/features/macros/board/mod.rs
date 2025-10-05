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
        Some($crate::game::block::BlockId($id))
    };
    (.) => {
        None
    }
}

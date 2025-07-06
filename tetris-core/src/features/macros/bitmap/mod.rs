#[macro_export]
macro_rules! bitmap {
    ( $( [$( $id:tt )+] )* ) => {
        $crate::features::bitmap::Bitmap::from_buf(
            [$(
                [$(
                    bitmap!($id)
                ),+]
            ),*]
        )
    };
    ($id:expr) => {
        Some($crate::ColorId($id))
    };
    (.) => {
        None
    }
}

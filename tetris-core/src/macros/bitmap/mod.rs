#[macro_export]
macro_rules! bitmap {
    ( $( [$( $id:tt )+] )* ) => {
        $crate::ui::bitmap::Bitmap::from_buf(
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

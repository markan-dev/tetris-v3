#[macro_export]
macro_rules! avec {
    ( $( $e:expr ),* $(,)? ) => {{
        let mut avec = $crate::arrayvec::ArrayVec::new();
        $( avec.push($e); )*
        avec
    }};
}

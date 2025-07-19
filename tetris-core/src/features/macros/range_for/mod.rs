#[macro_export]
macro_rules! range_for {
    ($iter:pat_param in $range:expr => $block:stmt) => {
        let mut index = $range.start;
        while index < $range.end {
            let $iter = index;
            $block
            index += 1;
        }
    };
}

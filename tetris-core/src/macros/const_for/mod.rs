#[macro_export]
macro_rules! const_for {
    ($iter:pat_param in $range:expr => $block:stmt) => {
        let mut index = $range.start;
        while index < $range.end {
            let $iter = index;
            $block
            index += 1;
        }
    };
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    #[test]
    fn test_const_for() {
        let mut expected = 0;
        const_for!(i in 0..2 => {
            assert_eq!(i, expected);
            expected += 1;
        });
    }
}

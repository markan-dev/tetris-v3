#[macro_export]
macro_rules! const_for {
    ($iter:pat_param in $range:expr => $block:stmt) => {
        let mut index = $range.start;
        let mut is_first = true;
        loop {
            if is_first {
                is_first = false;
            } else {
                index += 1;
            }
            if index >= $range.end {
                break;
            }
            let $iter = index;
            $block
        }
    };
}

#[cfg(test)]
mod tests {
    use arrayvec::ArrayVec;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_const_for() {
        let mut indices = ArrayVec::<_, 3>::new();
        const_for!(i in 0..3 => {
            indices.push(i);
        });
        assert_eq!(indices.as_slice(), &[0, 1, 2]);
    }
}

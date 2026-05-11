pub const fn sqrt_ceil(value: u8) -> u8 {
    let mut r: u8 = 0;
    loop {
        let (square, overflow) = r.overflowing_mul(r);
        if overflow || square >= value {
            return r;
        }
        r += 1;
    }
}

pub const fn div_ceil(lhs: u8, rhs: u8) -> u8 {
    (lhs + rhs - 1) / rhs
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_sqrt_ceil() {
        assert_eq!(sqrt_ceil(0), 0);
        assert_eq!(sqrt_ceil(1), 1);
        assert_eq!(sqrt_ceil(2), 2);
        assert_eq!(sqrt_ceil(3), 2);
        assert_eq!(sqrt_ceil(4), 2);
        assert_eq!(sqrt_ceil(5), 3);
        assert_eq!(sqrt_ceil(6), 3);
        assert_eq!(sqrt_ceil(8), 3);
        assert_eq!(sqrt_ceil(12), 4);
        assert_eq!(sqrt_ceil(143), 12);
        assert_eq!(sqrt_ceil(144), 12);
        assert_eq!(sqrt_ceil(145), 13);
        assert_eq!(sqrt_ceil(255), 16);
    }

    #[test]
    fn test_cell_layout() {
        fn layout(count: u8) -> (u8, u8) {
            let columns = sqrt_ceil(count);
            let rows = div_ceil(count, columns);
            (columns, rows)
        }
        assert_eq!(layout(6), (3, 2));
        assert_eq!(layout(10), (4, 3));
    }
}

use competition::gcd;

/// a の約数を小さい順にたどり、その倍数に最大の公約数を記録する。
fn gcd_row(a: u16, row: &mut [u16]) {
    if a == 0 {
        for (b, value) in row.iter_mut().enumerate() {
            *value = b as u16;
        }
    } else {
        for d in 1..=a {
            if a.is_multiple_of(d) {
                for value in row.iter_mut().step_by(usize::from(d)) {
                    *value = d;
                }
            }
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "約43億組。cargo test --release --test integer_exhaustive で検証"
)]
fn gcd_u16() {
    let mut row = vec![0; 1 << 16];
    for a in 0..=u16::MAX {
        gcd_row(a, &mut row);
        for b in 0..=u16::MAX {
            assert_eq!(gcd(a, b), row[usize::from(b)], "{a}, {b}");
        }
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "約43億組。cargo test --release --test integer_exhaustive で検証"
)]
fn gcd_i16() {
    let mut row = vec![0; 1 << 15];
    for a in -i16::MAX..=i16::MAX {
        gcd_row(a.unsigned_abs(), &mut row);
        for b in -i16::MAX..=i16::MAX {
            assert_eq!(
                gcd(a, b),
                row[usize::from(b.unsigned_abs())] as i16,
                "{a}, {b}"
            );
        }
    }
}

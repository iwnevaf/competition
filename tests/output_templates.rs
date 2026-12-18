use competition::{
    DisplayLine, IndexOrMinusOne, UnsignedToSigned, YesNo, to_signed_or_minus_one,
    to_string_or_minus_one, write_line, yes_no,
};
use std::fmt;
use std::io::{self, Write};
use std::panic::catch_unwind;

#[test]
fn yes_no_values() {
    assert_eq!(yes_no(true), "Yes");
    assert_eq!(yes_no(false), "No");
    assert_eq!(true.yes_no(), "Yes");
    assert_eq!(false.yes_no(), "No");
    assert_eq!((1 < 2).yes_no(), yes_no(1 < 2));
}

macro_rules! check_type {
    ($name:ident, $u:ty, $s:ty) => {
        #[test]
        fn $name() {
            let max = <$s>::MAX;
            let max_u = max as $u;
            let r: $s = to_signed_or_minus_one(None::<$u>);
            assert_eq!(r, -1);
            let r: $s = to_signed_or_minus_one(Some(0 as $u));
            assert_eq!(r, 0);
            let r: $s = to_signed_or_minus_one(Some(1 as $u));
            assert_eq!(r, 1);
            let r: $s = to_signed_or_minus_one(Some(max_u));
            assert_eq!(r, max);
            let r: $s = Some(max_u).to_signed_or_minus_one();
            assert_eq!(r, max);
            assert_eq!(to_string_or_minus_one(None::<$u>), "-1");
            assert_eq!(to_string_or_minus_one(Some(0 as $u)), "0");
            assert_eq!(to_string_or_minus_one(Some(max_u)), max.to_string());
            assert_eq!(Some(max_u).to_string_or_minus_one(), max.to_string());
            assert_eq!(None::<$u>.to_string_or_minus_one(), "-1");
            assert!(catch_unwind(|| to_signed_or_minus_one(Some(max_u + 1))).is_err());
            assert!(catch_unwind(|| to_signed_or_minus_one(Some(<$u>::MAX))).is_err());
            assert!(catch_unwind(|| Some(<$u>::MAX).to_signed_or_minus_one()).is_err());
            assert!(catch_unwind(|| to_string_or_minus_one(Some(<$u>::MAX))).is_err());
            // 型が対応する符号付き型になる
            let _: <$u as UnsignedToSigned>::Signed = max;
            // 小さな値で、文字列版が符号付き版の `to_string` と一致する
            for i in 0..=300u32 {
                let v = i.min(max_u as u32) as $u;
                assert_eq!(
                    to_string_or_minus_one(Some(v)),
                    to_signed_or_minus_one(Some(v)).to_string()
                );
            }
        }
    };
}
check_type!(index_usize, usize, isize);
check_type!(index_u8, u8, i8);
check_type!(index_u16, u16, i16);
check_type!(index_u32, u32, i32);
check_type!(index_u64, u64, i64);
check_type!(index_u128, u128, i128);

struct Point(i32, i32);
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<{}|{}>", self.0, self.1)
    }
}

fn written<T: fmt::Display + ?Sized>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    write_line(&mut out, value).unwrap();
    out
}

#[test]
fn write_line_matches_format() {
    macro_rules! check {
        ($($x:expr),* $(,)?) => { $(
            let expected = format!("{}\n", $x);
            assert_eq!(written(&$x), expected.as_bytes());
            let mut out = Vec::new();
            $x.write_line(&mut out).unwrap();
            assert_eq!(out, expected.as_bytes());
        )* };
    }
    check!(
        0,
        -1,
        42i64,
        i128::MIN,
        u128::MAX,
        1.5f64,
        -0.0f64,
        f64::NAN,
        f64::INFINITY,
        'x',
        "abc",
        String::from("string"),
        "",
        String::new(),
        "日本語と 空白",
        Point(3, -4),
        true,
        "multi\nline",
    );
    // `str`（サイズ不定）にも使える
    let s: &str = "slice";
    assert_eq!(written(s), b"slice\n");
}

#[test]
fn write_line_appends() {
    let mut out = Vec::new();
    1.write_line(&mut out).unwrap();
    "two".write_line(&mut out).unwrap();
    assert_eq!(out, b"1\ntwo\n");
}

struct Failing;
impl Write for Failing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("fail"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("fail"))
    }
}

#[test]
fn write_line_reports_errors() {
    assert!(write_line(&mut Failing, &1).is_err());
    assert!("x".write_line(&mut Failing).is_err());
}

#[test]
fn write_line_to_buf_writer() {
    let mut w = io::BufWriter::new(Vec::new());
    for i in 0..3 {
        i.write_line(&mut w).unwrap();
    }
    assert_eq!(w.into_inner().unwrap(), b"0\n1\n2\n");
}

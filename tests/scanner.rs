use competition::{Fp, Scanner};
use std::cell::RefCell;
use std::io::{self, BufRead, Cursor, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::time::{Duration, Instant};

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

const SEED: u64 = 0x9e37_79b9_7f4a_7c15;

/// `f` が panic することを確かめ、メッセージを返す。
fn panic_message(f: impl FnOnce()) -> String {
    let err = catch_unwind(AssertUnwindSafe(f)).expect_err("panic しなかった");
    err.downcast_ref::<String>()
        .cloned()
        .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

/// 読んだ行を記録する `BufRead`。
struct RecordingReader {
    inner: Cursor<Vec<u8>>,
    lines: Rc<RefCell<usize>>,
}

impl Read for RecordingReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl BufRead for RecordingReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.inner.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        self.inner.consume(amount)
    }

    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        *self.lines.borrow_mut() += 1;
        self.inner.read_line(buf)
    }
}

fn recording(input: &str) -> (Scanner, Rc<RefCell<usize>>) {
    let lines = Rc::new(RefCell::new(0));
    let reader = RecordingReader {
        inner: Cursor::new(input.as_bytes().to_vec()),
        lines: Rc::clone(&lines),
    };
    (Scanner::from_reader(reader), lines)
}

/// `new` と `from_reader` の両方の Scanner を作る。
fn both(input: &str) -> [Scanner; 2] {
    [
        Scanner::new(input),
        Scanner::from_reader(Cursor::new(input.as_bytes().to_vec())),
    ]
}

fn tokens(sc: &mut Scanner, n: usize) -> Vec<String> {
    (0..n).map(|_| sc.next_token().to_string()).collect()
}

#[test]
fn empty_and_blank_inputs_panic() {
    for input in ["", " ", "\n", " \t\r\n\x0C \n\n"] {
        for mut sc in both(input) {
            panic_message(|| {
                sc.next_token();
            });
        }
        for f in [
            (|sc: &mut Scanner| {
                sc.read::<u64>();
            }) as fn(&mut Scanner),
            |sc| {
                sc.usize();
            },
            |sc| {
                sc.i128();
            },
            |sc| {
                sc.f64();
            },
            |sc| {
                sc.char();
            },
            |sc| {
                sc.string();
            },
            |sc| {
                sc.usize1();
            },
            |sc| {
                sc.chars();
            },
            |sc| {
                sc.bytes();
            },
            |sc| {
                sc.u8s(1);
            },
        ] {
            for mut sc in both(input) {
                panic_message(|| f(&mut sc));
            }
        }
    }
}

#[test]
fn separators() {
    let inputs = [
        "a  b\tc\r\nd\x0Ce",
        "  a b c d e  ",
        "\n\na\n\nb\n c\t\n\r\nd e",
        "a\nb\nc\nd\ne",
        "a b c d e\n",
        "a\r\nb\r\nc\r\nd\r\ne\r\n",
    ];
    for input in inputs {
        for mut sc in both(input) {
            assert_eq!(tokens(&mut sc, 5), ["a", "b", "c", "d", "e"], "{input:?}");
            panic_message(|| {
                sc.next_token();
            });
        }
    }
}

#[test]
fn vertical_tab_is_not_a_separator() {
    // split_ascii_whitespace と同じく、\x0B は区切り文字ではない。
    for mut sc in both("a\x0Bb c") {
        assert_eq!(tokens(&mut sc, 2), ["a\x0Bb", "c"]);
    }
}

#[test]
fn non_ascii_tokens() {
    for mut sc in both("あい う\u{3000}え") {
        assert_eq!(sc.clone_token(), "あい");
        assert_eq!(sc.chars(), ['う', '\u{3000}', 'え']);
    }
    for mut sc in both("あい あい あ") {
        assert_eq!(sc.chars(), ['あ', 'い']);
        assert_eq!(sc.bytes().len(), 6);
        assert_eq!(sc.char(), 'あ');
    }
}

trait CloneToken {
    fn clone_token(&mut self) -> String;
}

impl CloneToken for Scanner {
    fn clone_token(&mut self) -> String {
        self.next_token().to_string()
    }
}

macro_rules! integer_bounds {
    ($($t:ident $many:ident),*) => {$(
        {
            let (min, max) = ($t::MIN, $t::MAX);
            let input = format!("{min} {max} 0");
            for mut sc in both(&input) {
                assert_eq!((sc.$t(), sc.$t(), sc.$t()), (min, max, 0), "{}", stringify!($t));
            }
            for mut sc in both(&input) {
                assert_eq!(sc.$many(3), [min, max, 0], "{}", stringify!($t));
            }
            for mut sc in both(&input) {
                assert_eq!((sc.read::<$t>(), sc.read::<$t>(), sc.read::<$t>()), (min, max, 0));
            }
            let below = (min as i128 - 1).to_string();
            let above = (max as u128 + 1).to_string();
            for token in [below, above, "1.0".into(), "x".into(), "1_0".into()] {
                let message = panic_message(|| {
                    Scanner::new(token.as_str()).$t();
                });
                assert!(message.contains(&format!("{token:?}")), "{message}");
                assert!(message.contains(stringify!($t)), "{message}");
            }
            assert_eq!(Scanner::new("+7").$t(), 7);
            assert_eq!(Scanner::new("").$many(0), Vec::<$t>::new());
        }
    )*};
}

#[test]
fn integer_bounds_and_errors() {
    integer_bounds!(
        i8 i8s, i16 i16s, i32 i32s, i64 i64s, isize isizes,
        u8 u8s, u16 u16s, u32 u32s, u64 u64s, usize usizes
    );
    // i128 の MIN - 1・u128 の MAX + 1 は整数型で作れないので個別に確かめる。
    assert_eq!(
        Scanner::new(format!("0 {}", u128::MAX)).u128s(2),
        [0, u128::MAX]
    );
    let (min, max) = (i128::MIN, i128::MAX);
    assert_eq!(Scanner::new(format!("{min} {max}")).i128s(2), [min, max]);
    for token in [
        "-170141183460469231731687303715884105729",
        "170141183460469231731687303715884105728",
    ] {
        panic_message(|| {
            Scanner::new(token).i128();
        });
    }
    panic_message(|| {
        Scanner::new("340282366920938463463374607431768211456").u128();
    });
}

macro_rules! all_integers {
    ($m:ident) => {
        $m!(
            i8 i8s, i16 i16s, i32 i32s, i64 i64s, i128 i128s, isize isizes,
            u8 u8s, u16 u16s, u32 u32s, u64 u64s, u128 u128s, usize usizes
        )
    };
}

#[test]
fn integer_helpers_panic_on_empty_input() {
    macro_rules! check {
        ($($one:ident $many:ident),*) => {$(
            for input in ["", " \r\n\t"] {
                for mut sc in both(input) {
                    panic_message(|| {
                        sc.$one();
                    });
                }
                for mut sc in both(input) {
                    panic_message(|| {
                        sc.$many(1);
                    });
                }
                for mut sc in both(&format!("{input}1")) {
                    panic_message(|| {
                        sc.$many(2);
                    });
                }
            }
        )*};
    }
    all_integers!(check);
}

#[test]
fn signs() {
    assert_eq!(Scanner::new("-0").i64(), 0);
    macro_rules! unsigned {
        ($($t:ident),*) => {$(
            for token in ["-1", "-0"] {
                panic_message(|| {
                    Scanner::new(token).$t();
                });
            }
        )*};
    }
    unsigned!(u8, u16, u32, u64, u128, usize);
    panic_message(|| {
        Scanner::new("+").i32();
    });
    panic_message(|| {
        Scanner::new("-").i32();
    });
}

#[test]
fn floats_chars_strings() {
    let mut sc = Scanner::new("1.5 -0.5 1e9 3");
    assert_eq!(sc.vec(4, Scanner::f64), [1.5, -0.5, 1e9, 3.0]);
    let mut sc = Scanner::new("a # 7");
    assert_eq!((sc.char(), sc.char(), sc.char()), ('a', '#', '7'));
    let message = panic_message(|| {
        Scanner::new("ab").char();
    });
    assert!(
        message.contains("\"ab\"") && message.contains("char"),
        "{message}"
    );
    let mut sc = Scanner::new("hello wörld");
    assert_eq!(sc.string(), "hello");
    assert_eq!(sc.string(), "wörld");
    let mut sc = Scanner::new("true false");
    assert!(sc.read::<bool>());
    assert!(!sc.read::<bool>());
}

#[test]
fn usize1() {
    let max = usize::MAX;
    let mut sc = Scanner::new(format!("1 2 {max}"));
    assert_eq!((sc.usize1(), sc.usize1(), sc.usize1()), (0, 1, max - 1));
    let message = panic_message(|| {
        Scanner::new("0").usize1();
    });
    assert!(message.contains("usize1"), "{message}");
    panic_message(|| {
        Scanner::new("-1").usize1();
    });
}

#[test]
fn read_infers_type() {
    fn takes_u16(x: u16) -> u16 {
        x
    }
    let mut sc = Scanner::new("1 2 3 65535");
    let a: u64 = sc.read();
    let b = sc.read::<u64>();
    let c = takes_u16(sc.read());
    let d: u16 = sc.read();
    assert_eq!((a, b, c, d), (1, 2, 3, 65535));
}

#[test]
fn read_consumes_token_even_on_error() {
    let mut sc = Scanner::new("x 5");
    panic_message(|| {
        sc.u32();
    });
    assert_eq!(sc.u32(), 5);
}

#[test]
fn vec_order_and_zero() {
    let mut sc = Scanner::new("1 2 3 4 5 6");
    let mut calls = 0;
    let empty: Vec<u8> = sc.vec(0, |_| {
        calls += 1;
        0
    });
    assert!(empty.is_empty());
    assert_eq!(calls, 0);
    assert_eq!(sc.vec(3, |sc| (sc.u8(), sc.u8())), [(1, 2), (3, 4), (5, 6)]);
    let mut sc = Scanner::new("a b c");
    let mut seen = vec![];
    let indices = sc.vec(3, |sc| {
        seen.push(sc.string());
        seen.len() - 1
    });
    assert_eq!(indices, [0, 1, 2]);
    assert_eq!(seen, ["a", "b", "c"]);
}

#[test]
fn evaluation_order() {
    // タプル式・関数の引数・添字式は左から右に評価される。
    let mut sc = Scanner::new("1 2 3 4 1 2");
    assert_eq!((sc.usize(), sc.usize()), (1, 2));
    assert_eq!(i64::max(sc.i64(), sc.i64()), 4);
    let grid = [[0, 1, 2], [3, 4, 5]];
    assert_eq!(grid[sc.usize1()][sc.usize1()], 1);

    // docs/modules/scanner/internals.md の注意: プリミティブ型の複合代入は右辺を先に評価する。
    let mut sc = Scanner::new("2 5");
    let mut cnt = [0u64; 10];
    cnt[sc.usize1()] += sc.u64();
    assert_eq!(cnt[4], 2);
    let mut sc = Scanner::new("2 5");
    let mut cnt = [0u64; 10];
    let (i, x) = (sc.usize1(), sc.u64());
    cnt[i] += x;
    assert_eq!(cnt[1], 5);
}

#[test]
fn plural_helpers_delegate() {
    let mut rng = XorShift(SEED);
    for n in [0, 1, 5, 100] {
        let values: Vec<u64> = (0..n).map(|_| rng.next() % 100).collect();
        let input = values
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        macro_rules! check {
            ($($one:ident $many:ident),*) => {$(
                assert_eq!(
                    Scanner::new(input.as_str()).$many(n),
                    Scanner::new(input.as_str()).vec(n, Scanner::$one)
                );
            )*};
        }
        check!(
            i8 i8s, i16 i16s, i32 i32s, i64 i64s, i128 i128s, isize isizes,
            u8 u8s, u16 u16s, u32 u32s, u64 u64s, u128 u128s, usize usizes
        );
        let mut sc = Scanner::new(format!("{input} 9"));
        assert_eq!(sc.u64s(n), values);
        assert_eq!(sc.u64(), 9, "複数形は n 個だけ読む");
    }
}

#[test]
fn reader_reads_lazily() {
    let (mut sc, lines) = recording("1 2\n\n\n3\n4");
    assert_eq!(*lines.borrow(), 0);
    assert_eq!(sc.u32(), 1);
    assert_eq!(*lines.borrow(), 1);
    assert_eq!(sc.u32(), 2);
    assert_eq!(*lines.borrow(), 1, "同じ行の残りを使う");
    assert_eq!(sc.u32(), 3);
    assert_eq!(*lines.borrow(), 4, "空行を飛ばし、3 を含む行までだけ読む");
    assert_eq!(sc.u32(), 4, "最後の行に改行がなくても読める");
    assert_eq!(*lines.borrow(), 5);
    let message = panic_message(|| {
        sc.u32();
    });
    assert!(message.contains("EOF"), "{message}");
}

#[test]
fn reader_does_not_wait_for_next_line() {
    // 2 行目を読もうとすると panic する reader。1 行目のトークンだけなら読める。
    struct OneLine(Option<String>);
    impl Read for OneLine {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            unreachable!()
        }
    }
    impl BufRead for OneLine {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            unreachable!()
        }
        fn consume(&mut self, _: usize) {
            unreachable!()
        }
        fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
            let line = self.0.take().expect("2 行目を読もうとした");
            buf.push_str(&line);
            Ok(line.len())
        }
    }
    let mut sc = Scanner::from_reader(OneLine(Some("? 5\n".into())));
    assert_eq!((sc.char(), sc.u32()), ('?', 5));
}

#[test]
fn reader_errors_panic() {
    let mut sc = Scanner::from_reader(Cursor::new(vec![b'1', b' ', 0xff, b'\n']));
    panic_message(|| {
        sc.u8();
    });
    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("broken"))
        }
    }
    let mut sc = Scanner::from_reader(io::BufReader::new(Failing));
    let message = panic_message(|| {
        sc.u8();
    });
    assert!(message.contains("broken"), "{message}");
}

#[test]
fn random_tokens_roundtrip() {
    let mut rng = XorShift(SEED ^ 1);
    let separators = [" ", "  ", "\t", "\n", "\r\n", "\n\n", " \r\n\t", "\x0C"];
    for case in 0..2000 {
        let n = rng.below(20);
        let expected: Vec<String> = (0..n)
            .map(|_| match rng.below(4) {
                0 => (rng.next() as i64).to_string(),
                1 => rng.next().to_string(),
                2 => (((rng.next() as u128) << 64 | rng.next() as u128) as i128).to_string(),
                _ => (0..1 + rng.below(5))
                    .map(|_| ['a', 'Z', '#', '.', 'あ'][rng.below(5)])
                    .collect(),
            })
            .collect();
        let mut input = String::new();
        for token in &expected {
            input.push_str(separators[rng.below(separators.len())]);
            input.push_str(token);
        }
        if rng.below(2) == 0 {
            input.push_str(separators[rng.below(separators.len())]);
        }
        for mut sc in both(&input) {
            assert_eq!(tokens(&mut sc, n), expected, "case {case}: {input:?}");
            panic_message(|| {
                sc.next_token();
            });
        }
    }
}

#[test]
fn random_integers_roundtrip() {
    let mut rng = XorShift(SEED ^ 2);
    for _ in 0..200 {
        let values: Vec<i64> = (0..rng.below(50)).map(|_| rng.next() as i64).collect();
        let n = values.len();
        let input = values
            .iter()
            .map(|v| format!("{v}{}", [" ", "\n", "\r\n"][rng.below(3)]))
            .collect::<String>();
        for mut sc in both(&input) {
            assert_eq!(sc.i64s(n), values, "{input:?}");
        }
    }
}

#[test]
fn random_integers_all_types() {
    let mut rng = XorShift(SEED ^ 5);
    let separators = [" ", "\t", "\n", "\r\n", "\n\n", " \r\n\t", "\x0C"];
    macro_rules! check {
        ($($one:ident $many:ident),*) => {$(
            for case in 0..200 {
                let n = rng.below(30);
                // 上位ビットまで使い、全範囲から選ぶ。端の値も混ぜる。
                let values: Vec<$one> = (0..n)
                    .map(|_| match rng.below(8) {
                        0 => $one::MIN,
                        1 => $one::MAX,
                        _ => ((rng.next() as u128) << 64 | rng.next() as u128) as $one,
                    })
                    .collect();
                let mut input = String::new();
                for v in &values {
                    input.push_str(separators[rng.below(separators.len())]);
                    input.push_str(&v.to_string());
                }
                for mut sc in both(&input) {
                    assert_eq!(sc.$many(n), values, "{} case {case}: {input:?}", stringify!($one));
                }
                for mut sc in both(&input) {
                    let singles: Vec<$one> = (0..n).map(|_| sc.$one()).collect();
                    assert_eq!(singles, values, "{} case {case}", stringify!($one));
                }
            }
        )*};
    }
    all_integers!(check);
}

const MOD: u32 = 998_244_353;
type Mint = Fp<MOD>;

/// 10 進の文字列を `p` で割った余りを、Fp と独立に計算する。
fn naive_mod_str(s: &str, p: u32) -> u32 {
    let (negative, digits) = match s.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let r = digits.bytes().fold(0u128, |acc, b| {
        (acc * 10 + u128::from(b - b'0')) % u128::from(p)
    });
    let r = r as u32;
    if negative && r != 0 { p - r } else { r }
}

#[test]
fn fp_from_str_fixed() {
    for (s, expected) in [
        ("0", 0),
        ("998244352", 998_244_352),
        ("998244353", 0),
        ("998244354", 1),
        ("-1", 998_244_352),
        ("+5", 5),
        ("-998244353", 0),
        ("-0", 0),
        ("000123", 123),
    ] {
        assert_eq!(s.parse::<Mint>().unwrap().value(), expected, "{s}");
    }
    let hundred = "1234567890".repeat(10);
    assert_eq!(
        hundred.parse::<Mint>().unwrap().value(),
        naive_mod_str(&hundred, MOD)
    );
    assert_eq!("1".parse::<Fp<2>>().unwrap().value(), 1);
    assert_eq!("-1".parse::<Fp<2>>().unwrap().value(), 1);
    assert_eq!("-2147483647".parse::<Fp<2147483647>>().unwrap().value(), 0);
    for s in ["", "-", "+", "1a", " 1", "1 ", "1.0", "--1", "+-1", "１"] {
        let err = s.parse::<Mint>().expect_err(s);
        assert!(!err.to_string().is_empty());
    }
    let mut sc = Scanner::new("3 -1");
    let a = sc.read::<Mint>();
    let b: Mint = sc.read();
    assert_eq!((a.value(), b.value()), (3, MOD - 1));
}

#[test]
fn fp_from_str_random() {
    let mut rng = XorShift(SEED ^ 3);
    for _ in 0..20_000 {
        let v = ((rng.next() as u128) << 64 | rng.next() as u128) as i128;
        let v = v >> rng.below(128);
        let s = v.to_string();
        assert_eq!(s.parse::<Mint>().unwrap(), Mint::from(v), "{s}");
        assert_eq!(s.parse::<Fp<7>>().unwrap(), Fp::<7>::from(v), "{s}");
        let long: String = (0..1 + rng.below(80))
            .map(|_| char::from(b'0' + rng.below(10) as u8))
            .collect();
        let long = format!("{}{long}", ["", "-", "+"][rng.below(3)]);
        assert_eq!(
            long.parse::<Mint>().unwrap().value(),
            naive_mod_str(&long, MOD),
            "{long}"
        );
    }
}

#[test]
fn large_input() {
    let n = 2_000_000;
    let mut rng = XorShift(SEED ^ 4);
    let values: Vec<i64> = (0..n).map(|_| rng.next() as i64).collect();
    let input = values
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 10 } else { 1 });
    let start = Instant::now();
    let mut sc = Scanner::new(input);
    let actual = sc.i64s(n);
    let elapsed = start.elapsed();
    assert_eq!(actual, values);
    assert!(elapsed <= limit, "{elapsed:?}");
    println!("{n} 個の i64: {elapsed:.3?}");
}

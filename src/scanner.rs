use std::any::type_name;
use std::fmt::Debug;
use std::io::{self, BufRead};
use std::str::FromStr;

/// 入力を空白と改行で区切り、先頭から 1 つずつ、指定した型で読む。
///
/// 連続した空白や空行は 1 つの区切りとみなすので、行を意識しなくてよい。値は、メソッドを呼んだ順に読まれる。
///
/// - 作る: [`Scanner::new`]（入力の全体を渡す）・[`Scanner::interactive`]（インタラクティブ問題）
/// - 整数: `sc.usize()`・`sc.i64()`・`sc.u64()` など、型の名前のメソッド。`n` 個なら `sc.i64s(n)`
/// - 1 始まりの番号: `sc.usize1()`（1 を引いて返す）
/// - 文字列: [`string`](Self::string)・[`chars`](Self::chars)・[`bytes`](Self::bytes)・[`char`](Self::char)
/// - ほかの型: `sc.read::<T>()`。くり返し: [`sc.vec(n, f)`](Self::vec)
///
/// トークンが足りないときと、型に合わないときはパニックする。
///
/// `cnt[sc.usize1()] += sc.u64();` のような組み込みの数値型の複合代入では、右辺が先に読まれる。先に `let` で受ける。
///
/// ```
/// use competition::Scanner;
///
/// // 提出コードでは Scanner::new(std::io::read_to_string(std::io::stdin()).unwrap())
/// let mut sc = Scanner::new("3 2\n1 -2 3\nabc\n");
/// let (n, k) = (sc.usize(), sc.usize1());
/// assert_eq!((n, k), (3, 1));
/// assert_eq!(sc.i64s(n), [1, -2, 3]);
/// assert_eq!(sc.string(), "abc");
/// ```
pub struct Scanner {
    buf: String,
    pos: usize,
    reader: Option<Box<dyn BufRead>>,
}

impl Scanner {
    /// 入力の全体 `input` を先頭から読む `Scanner` を返す。入力の長さに比例する時間がかかる。
    ///
    /// 提出コードでは `Scanner::new(std::io::read_to_string(std::io::stdin()).unwrap())` と書く。
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            buf: input.into(),
            pos: 0,
            reader: None,
        }
    }

    /// `reader` から、トークンが必要になったときだけ 1 行ずつ読む `Scanner` を返す。
    ///
    /// 入力が尽きたとき、読み取りに失敗したとき、UTF-8 でない行を読んだときは、値を読む時点でパニックする。
    pub fn from_reader(reader: impl BufRead + 'static) -> Self {
        Self {
            buf: String::new(),
            pos: 0,
            reader: Some(Box::new(reader)),
        }
    }

    /// 標準入力から、トークンが必要になったときだけ 1 行ずつ読む `Scanner` を返す。インタラクティブ問題で使う。
    ///
    /// 出力には、行ごとに送り出す `println!` を使う。この `Scanner` を使う間は `io::stdin()` を直接読まない（止まる）。
    pub fn interactive() -> Self {
        Self::from_reader(io::stdin().lock())
    }

    /// 次のトークンを、変換せずに文字列のまま返す。残っていなければパニックする。読む長さに比例する時間がかかる。
    pub fn next_token(&mut self) -> &str {
        loop {
            let bytes = self.buf.as_bytes();
            while self.pos < bytes.len() && bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
            if self.pos < bytes.len() {
                break;
            }
            let reader = self
                .reader
                .as_mut()
                .expect("Scanner: no more tokens in the input");
            self.buf.clear();
            self.pos = 0;
            let read = reader
                .read_line(&mut self.buf)
                .unwrap_or_else(|err| panic!("Scanner: failed to read a line: {err}"));
            assert!(read > 0, "Scanner: no more tokens before EOF");
        }
        let start = self.pos;
        let bytes = self.buf.as_bytes();
        while self.pos < bytes.len() && !bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        &self.buf[start..self.pos]
    }

    /// 次のトークンを `T` に変換して返す。`T` は `FromStr` を実装した型。`sc.read::<T>()` か `let x: T = sc.read();` と書く。
    ///
    /// トークンが残っていないか、変換できなければパニックする。
    ///
    /// ```
    /// use competition::{Fp, Scanner};
    ///
    /// let mut sc = Scanner::new("1.5 -1");
    /// assert_eq!(sc.read::<f64>(), 1.5);
    /// let x: Fp<998_244_353> = sc.read();
    /// assert_eq!(x.value(), 998_244_352);
    /// ```
    pub fn read<T>(&mut self) -> T
    where
        T: FromStr,
        T::Err: Debug,
    {
        let token = self.next_token();
        match token.parse() {
            Ok(value) => value,
            Err(err) => panic!(
                "Scanner: failed to parse {token:?} as {}: {err:?}",
                type_name::<T>()
            ),
        }
    }

    /// `f(sc)` を `n` 回呼び、戻り値を呼んだ順に並べて返す。`n = 0` なら何も読まない。
    ///
    /// ```
    /// use competition::Scanner;
    ///
    /// let mut sc = Scanner::new("ab cd 1 2 2 3");
    /// assert_eq!(sc.vec(2, Scanner::string), ["ab", "cd"]);
    /// assert_eq!(sc.vec(2, |sc| (sc.usize1(), sc.usize1())), [(0, 1), (1, 2)]);
    /// ```
    pub fn vec<T>(&mut self, n: usize, mut f: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..n).map(|_| f(self)).collect()
    }

    /// 次のトークンを `f64` として読んで返す。トークンが残っていないか、変換できなければパニックする。
    pub fn f64(&mut self) -> f64 {
        self.read()
    }

    /// 次のトークンを 1 文字として読んで返す。トークンが残っていないか、2 文字以上ならパニックする。
    pub fn char(&mut self) -> char {
        self.read()
    }

    /// 次のトークンを `String` で返す。残っていなければパニックする。
    pub fn string(&mut self) -> String {
        self.read()
    }

    /// 次のトークンを整数として読み、1 を引いて返す。1 始まりの番号を 0 始まりに直すのに使う。0 か、整数でなければパニックする。
    pub fn usize1(&mut self) -> usize {
        self.usize()
            .checked_sub(1)
            .expect("Scanner: usize1 read 0, which is not a 1-indexed value")
    }

    /// 次のトークンを文字の列 `Vec<char>` で返す。`"abc"` なら `['a', 'b', 'c']`。残っていなければパニックする。
    pub fn chars(&mut self) -> Vec<char> {
        self.next_token().chars().collect()
    }

    /// 次のトークンをバイトの列 `Vec<u8>` で返す。`"abc"` なら `[b'a', b'b', b'c']`。残っていなければパニックする。
    pub fn bytes(&mut self) -> Vec<u8> {
        self.next_token().bytes().collect()
    }
}

macro_rules! impl_integer_helpers {
    ($($one:ident $many:ident),*) => {
        impl Scanner {
            $(
                /// 次のトークンを、メソッドの名前の整数型として読んで返す。
                ///
                /// トークンが残っていないか、その型の整数でなければ（範囲外も含む）パニックする。
                pub fn $one(&mut self) -> $one {
                    self.read()
                }

                /// 次の `n` 個のトークンを、メソッドの名前から `s` を除いた整数型として読み、順に並べて返す。
                ///
                /// トークンが足りないか、その型の整数でなければ（範囲外も含む）パニックする。
                pub fn $many(&mut self, n: usize) -> Vec<$one> {
                    self.vec(n, Self::$one)
                }
            )*
        }
    };
}

impl_integer_helpers!(
    i8 i8s, i16 i16s, i32 i32s, i64 i64s, i128 i128s, isize isizes,
    u8 u8s, u16 u16s, u32 u32s, u64 u64s, u128 u128s, usize usizes
);

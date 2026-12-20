use std::any::type_name;
use std::fmt::Debug;
use std::io::{self, BufRead};
use std::str::FromStr;

/// 空白（ASCII の空白文字）で区切られたトークンを先頭から順に読む。
///
/// ```
/// use competition::Scanner;
/// let mut sc = Scanner::new("3 2\n1 -2 3\n");
/// let (n, k) = (sc.usize(), sc.usize1());
/// assert_eq!((n, k), (3, 1));
/// assert_eq!(sc.i64s(n), [1, -2, 3]);
/// ```
pub struct Scanner {
    buf: String,
    pos: usize,
    reader: Option<Box<dyn BufRead>>,
}

impl Scanner {
    /// 入力全体を受け取る。提出コードでは main で標準入力を読み切って渡す。
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            buf: input.into(),
            pos: 0,
            reader: None,
        }
    }

    /// `reader` から、トークンが必要になったときだけ 1 行ずつ読み足す。
    /// EOF でトークンがない・I/O エラー・UTF-8 でない行は、読もうとした時点で panic する。
    pub fn from_reader(reader: impl BufRead + 'static) -> Self {
        Self {
            buf: String::new(),
            pos: 0,
            reader: Some(Box::new(reader)),
        }
    }

    /// 標準入力を [`Scanner::from_reader`] で読む。インタラクティブ問題で使う。
    /// 標準入力のロックを持ち続けるので、この `Scanner` を使う間は `io::stdin()` を直接読まない。
    pub fn interactive() -> Self {
        Self::from_reader(io::stdin().lock())
    }

    /// 次のトークンを返し、読み取り位置を進める。トークンが残っていなければ panic する。
    /// 長さ `L` のトークンの前に `S` バイトの空白があれば `O(S + L)`。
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

    /// 次のトークンを `T` に変換する。`let x: T = sc.read();` でも `sc.read::<T>()` でも使える。
    /// 変換に失敗したら、トークンと型名を含むメッセージで panic する。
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

    /// `f` を `n` 回呼んだ結果を、呼んだ順に Vec にする。`n == 0` なら `f` を呼ばない。
    pub fn vec<T>(&mut self, n: usize, mut f: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..n).map(|_| f(self)).collect()
    }

    /// `f64` を読む。`read::<f64>()` と同じ。
    pub fn f64(&mut self) -> f64 {
        self.read()
    }

    /// 1 文字のトークンを読む。`read::<char>()` と同じで、2 文字以上なら panic する。
    pub fn char(&mut self) -> char {
        self.read()
    }

    /// トークンを `String` として読む。`read::<String>()` と同じ。
    pub fn string(&mut self) -> String {
        self.read()
    }

    /// 1 始まりの値を読んで 0 始まりにする。0 を読んだら panic する。
    pub fn usize1(&mut self) -> usize {
        self.usize()
            .checked_sub(1)
            .expect("Scanner: usize1 read 0, which is not a 1-indexed value")
    }

    /// 次のトークンを文字（Unicode のスカラー値）の列にする。
    pub fn chars(&mut self) -> Vec<char> {
        self.next_token().chars().collect()
    }

    /// 次のトークンをバイト列にする。
    pub fn bytes(&mut self) -> Vec<u8> {
        self.next_token().bytes().collect()
    }
}

macro_rules! impl_integer_helpers {
    ($($one:ident $many:ident),*) => {
        impl Scanner {
            $(
                /// メソッド名の整数型を読む。`read` と同じ。
                pub fn $one(&mut self) -> $one {
                    self.read()
                }

                /// メソッド名の整数型を `n` 個読む。`vec(n, Self::<単数形>)` と同じ。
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

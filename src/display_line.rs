use std::fmt::Display;
use std::io::{self, Write};

/// `writer` に、`value` と改行を書く。`writeln!(writer, "{}", value)` と同じ。書き込みに失敗したら `Err` を返す。出力の長さに比例する時間がかかる。
pub fn write_line<W: Write, T: Display + ?Sized>(writer: &mut W, value: &T) -> io::Result<()> {
    writeln!(writer, "{}", value)
}

/// 標準出力に、`value` と改行を書く。`println!("{}", value)` と同じ。
///
/// 1 行ごとに送り出すので、行数が多いと遅い。そのときは `BufWriter` に `write_line` か `writeln!` で書く。出力の長さに比例する時間がかかる。
pub fn println_display<T: Display + ?Sized>(value: &T) {
    println!("{}", value)
}

/// `Display` を実装した値を、改行を付けて出力するメソッド。使うには `use competition::DisplayLine;` が要る。
///
/// ```
/// use competition::DisplayLine;
///
/// 42.println(); // 標準出力に 42 と改行を書く
/// let mut out = Vec::new();
/// "abc".write_line(&mut out).unwrap();
/// assert_eq!(out, b"abc\n");
/// ```
pub trait DisplayLine: Display {
    /// 標準出力に、値と改行を書く。`println!("{}", 値)` と同じ。
    ///
    /// 1 行ごとに送り出すので、行数が多いと遅い。そのときは `BufWriter` に `write_line` か `writeln!` で書く。出力の長さに比例する時間がかかる。
    fn println(&self) {
        println_display(self)
    }

    /// `writer` に、値と改行を書く。`writeln!(writer, "{}", 値)` と同じ。書き込みに失敗したら `Err` を返す。出力の長さに比例する時間がかかる。
    fn write_line<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        write_line(writer, self)
    }
}

impl<T: Display + ?Sized> DisplayLine for T {}

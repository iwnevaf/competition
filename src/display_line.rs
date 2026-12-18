use std::fmt::Display;
use std::io::{self, Write};

/// `value` を `Display` で整形し、末尾に `\n` を付けて `writer` に書く。
/// `writeln!(writer, "{}", value)` と同じ。
pub fn write_line<W: Write, T: Display + ?Sized>(writer: &mut W, value: &T) -> io::Result<()> {
    writeln!(writer, "{}", value)
}

/// `println!("{}", value)` と同じく標準出力に 1 行出力する。
pub fn println_display<T: Display + ?Sized>(value: &T) {
    println!("{}", value)
}

/// `Display` の値を 1 行出力するメソッド。
pub trait DisplayLine: Display {
    /// [`println_display`] と同じ。
    fn println(&self) {
        println_display(self)
    }

    /// [`write_line`] と同じ。
    fn write_line<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        write_line(writer, self)
    }
}

impl<T: Display + ?Sized> DisplayLine for T {}

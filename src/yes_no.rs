/// `true` なら `"Yes"`、`false` なら `"No"` を返す。O(1)。
///
/// ```
/// use competition::yes_no;
///
/// assert_eq!(yes_no(1 < 2), "Yes");
/// ```
pub fn yes_no(value: bool) -> &'static str {
    if value { "Yes" } else { "No" }
}

/// 真偽値を出力用の文字列に変えるメソッド `b.yes_no()`。使うには `use competition::YesNo;` が要る。
pub trait YesNo {
    /// `true` なら `"Yes"`、`false` なら `"No"` を返す。O(1)。
    ///
    /// ```
    /// use competition::YesNo;
    ///
    /// assert_eq!((1 < 2).yes_no(), "Yes");
    /// ```
    fn yes_no(self) -> &'static str;
}

impl YesNo for bool {
    /// `true` なら `"Yes"`、`false` なら `"No"` を返す。O(1)。
    fn yes_no(self) -> &'static str {
        yes_no(self)
    }
}

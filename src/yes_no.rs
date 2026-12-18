/// `true` なら `"Yes"`、`false` なら `"No"` を返す。
pub fn yes_no(value: bool) -> &'static str {
    if value { "Yes" } else { "No" }
}

/// `bool` から `Yes` / `No` の文字列を得る。
pub trait YesNo {
    /// [`yes_no`](fn@yes_no) と同じ。
    fn yes_no(self) -> &'static str;
}

impl YesNo for bool {
    fn yes_no(self) -> &'static str {
        yes_no(self)
    }
}

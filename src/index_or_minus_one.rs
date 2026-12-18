use std::fmt::Display;

/// 符号なし整数と、同じ幅の符号付き整数の対応。
pub trait UnsignedToSigned: Copy {
    /// 同じ幅の符号付き整数型。
    type Signed: Display;
    /// 値を保ったまま符号付きにする。`Signed::MAX` を超える値では panic する。
    fn to_signed(self) -> Self::Signed;
    /// `Signed` の `-1`。
    fn minus_one() -> Self::Signed;
}

macro_rules! impl_unsigned_to_signed {
    ($($u:ty => $s:ty),* $(,)?) => { $(
        impl UnsignedToSigned for $u {
            type Signed = $s;
            fn to_signed(self) -> $s {
                <$s>::try_from(self)
                    .unwrap_or_else(|_| panic!("{} は {} に収まらない", self, stringify!($s)))
            }
            fn minus_one() -> $s {
                -1
            }
        }
    )* };
}

impl_unsigned_to_signed!(
    usize => isize,
    u8 => i8,
    u16 => i16,
    u32 => i32,
    u64 => i64,
    u128 => i128,
);

/// `Some(i)` なら `i` を同じ幅の符号付き整数にした値、`None` なら `-1` を返す。
/// `i` が符号付き側の最大値を超えるときは panic する。
pub fn to_signed_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> T::Signed {
    value.map_or_else(T::minus_one, T::to_signed)
}

/// [`to_signed_or_minus_one`] の 10 進表記を返す。`Some(3)` は `"3"`、`None` は `"-1"`。
pub fn to_string_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> String {
    to_signed_or_minus_one(value).to_string()
}

/// `Option<T>` から `-1` を使った出力用の値を得る。
pub trait IndexOrMinusOne {
    /// 同じ幅の符号付き整数型。
    type Signed;
    /// [`to_signed_or_minus_one`] と同じ。
    fn to_signed_or_minus_one(self) -> Self::Signed;
    /// [`to_string_or_minus_one`] と同じ。
    fn to_string_or_minus_one(self) -> String;
}

impl<T: UnsignedToSigned> IndexOrMinusOne for Option<T> {
    type Signed = T::Signed;
    fn to_signed_or_minus_one(self) -> T::Signed {
        to_signed_or_minus_one(self)
    }
    fn to_string_or_minus_one(self) -> String {
        to_string_or_minus_one(self)
    }
}

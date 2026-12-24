use std::fmt::Display;

/// 同じ幅の符号付き整数がある符号なし整数。`usize`・`u8`〜`u128` に実装してあり、利用者が実装する必要はない。
pub trait UnsignedToSigned: Copy {
    /// 同じ幅の符号付き整数型。
    type Signed: Display;
    /// 同じ値の符号付き整数を返す。`Signed::MAX` を超える値ではパニックする。
    fn to_signed(self) -> Self::Signed;
    /// `Signed` の `-1` を返す。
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

/// 値 `i` があれば `i`、なければ `-1` を、同じ幅の符号付き整数で返す（`Option<usize>` なら `isize`）。O(1)。
///
/// `i` が符号付き整数の最大値を超えるときはパニックする。
///
/// ```
/// use competition::to_signed_or_minus_one;
///
/// assert_eq!(to_signed_or_minus_one(Some(3_usize)), 3);
/// assert_eq!(to_signed_or_minus_one(None::<usize>), -1);
/// ```
pub fn to_signed_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> T::Signed {
    value.map_or_else(T::minus_one, T::to_signed)
}

/// 値 `i` があれば `i`、なければ `-1` の 10 進表記を返す。`Some(3)` は `"3"`、`None` は `"-1"`。桁数に比例する時間がかかる。
///
/// `i` が符号付き整数の最大値を超えるときはパニックする。
pub fn to_string_or_minus_one<T: UnsignedToSigned>(value: Option<T>) -> String {
    to_signed_or_minus_one(value).to_string()
}

/// 符号なし整数の `Option` を、「値か `-1`」に変えるメソッド。使うには `use competition::IndexOrMinusOne;` が要る。
///
/// ```
/// use competition::IndexOrMinusOne;
///
/// let a = [1, 3, 5];
/// assert_eq!(a.iter().position(|&x| x >= 4).to_signed_or_minus_one(), 2);
/// assert_eq!(a.iter().position(|&x| x >= 6).to_signed_or_minus_one(), -1);
/// ```
pub trait IndexOrMinusOne {
    /// 同じ幅の符号付き整数型。
    type Signed;
    /// 値 `i` があれば `i`、なければ `-1` を、同じ幅の符号付き整数で返す（`Option<usize>` なら `isize`）。O(1)。
    ///
    /// `i` が符号付き整数の最大値を超えるときはパニックする。
    fn to_signed_or_minus_one(self) -> Self::Signed;
    /// 値 `i` があれば `i`、なければ `-1` の 10 進表記を返す。`Some(3)` は `"3"`、`None` は `"-1"`。桁数に比例する時間がかかる。
    ///
    /// `i` が符号付き整数の最大値を超えるときはパニックする。
    fn to_string_or_minus_one(self) -> String;
}

impl<T: UnsignedToSigned> IndexOrMinusOne for Option<T> {
    type Signed = T::Signed;
    /// 値 `i` があれば `i`、なければ `-1` を、同じ幅の符号付き整数で返す（`Option<usize>` なら `isize`）。O(1)。
    ///
    /// `i` が符号付き整数の最大値を超えるときはパニックする。
    fn to_signed_or_minus_one(self) -> T::Signed {
        to_signed_or_minus_one(self)
    }
    /// 値 `i` があれば `i`、なければ `-1` の 10 進表記を返す。`Some(3)` は `"3"`、`None` は `"-1"`。桁数に比例する時間がかかる。
    ///
    /// `i` が符号付き整数の最大値を超えるときはパニックする。
    fn to_string_or_minus_one(self) -> String {
        to_string_or_minus_one(self)
    }
}

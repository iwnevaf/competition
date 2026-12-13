use std::ops::Add;

/// `values` の累積和を先頭から順に返す。
///
/// `values` は有限とし、`zero` には加法単位元を渡す。戻り値の先頭は `zero` で、
/// `k` 番目の要素は先頭 `k` 個の和を表す。空入力の結果は `[zero]`。
/// 加算とオーバーフロー時の挙動は `T` の [`Add`] に従う。
///
/// `n` 個の要素を一度走査し、それぞれに対して複製と加算を 1 回ずつ行う。
/// これらが定数時間なら、時間計算量と結果の要素数は `O(n)`。
pub fn prefix_sums<T>(values: impl IntoIterator<Item = T>, zero: T) -> Vec<T>
where
    T: Clone + Add<Output = T>,
{
    let mut sums = vec![zero];
    for value in values {
        let sum = sums[sums.len() - 1].clone() + value;
        sums.push(sum);
    }
    sums
}

/// イテレーターチェーンから累積和を作るための拡張トレイト。
pub trait PrefixSumsExt: Iterator {
    /// イテレーターを消費して、`zero` から始まる累積和を返す。
    ///
    /// 入力の前提条件、加算の挙動、計算量は自由関数 [`prefix_sums()`] と同じ。
    fn prefix_sums(self, zero: Self::Item) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Clone + Add<Output = Self::Item>,
    {
        prefix_sums(self, zero)
    }
}

impl<I: Iterator> PrefixSumsExt for I {}

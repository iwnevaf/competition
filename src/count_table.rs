use std::borrow::Borrow;
use std::collections::{BTreeMap, btree_map};

/// 値ごとの出現回数を、キーの昇順に保つ疎な表。
///
/// 回数が 0 のキーは保持しない。そのため、`distinct`・`iter`・`==` は
/// 回数が 1 以上のキーだけを対象にし、同じ多重集合は作り方によらず等しい。
/// キーの比較が定数時間なら、メモリ使用量は異なるキーの種類数 `d` に対して `O(d)`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountTable<K> {
    counts: BTreeMap<K, usize>,
    total: usize,
}

impl<K> Default for CountTable<K> {
    fn default() -> Self {
        Self {
            counts: BTreeMap::new(),
            total: 0,
        }
    }
}

impl<K: Ord> CountTable<K> {
    /// 空の表を作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// `key` の回数を 1 増やす。
    ///
    /// 回数と [`total`](Self::total) は `usize` に収まる前提とし、溢れたときは
    /// `usize` の加算に従う。時間計算量は `O(log d)`。
    pub fn add(&mut self, key: K) {
        self.add_many(key, 1);
    }

    /// `key` の回数を `times` 増やす。`times == 0` なら何もせず、キーも作らない。
    ///
    /// 回数のオーバーフローは [`add`](Self::add) と同じ。時間計算量は `O(log d)`。
    pub fn add_many(&mut self, key: K, times: usize) {
        if times == 0 {
            return;
        }
        *self.counts.entry(key).or_insert(0) += times;
        self.total += times;
    }

    /// `key` の回数を 1 減らし、減らせたかどうかを返す。
    ///
    /// 回数が 0 のキーには何もせず `false` を返す（パニックしない）。回数が 0 に
    /// なったキーは表から消える。時間計算量は `O(log d)`。
    pub fn remove<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let Some(count) = self.counts.get_mut(key) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            self.counts.remove(key);
        }
        self.total -= 1;
        true
    }

    /// `key` の回数を返す。含まれないキーは 0。時間計算量は `O(log d)`。
    pub fn count<Q>(&self, key: &Q) -> usize
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// 全キーの回数の合計を返す。時間計算量は `O(1)`。
    pub fn total(&self) -> usize {
        self.total
    }

    /// 回数が 1 以上のキーの種類数を返す。時間計算量は `O(1)`。
    pub fn distinct(&self) -> usize {
        self.counts.len()
    }

    /// 表が空なら `true`。
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// 回数が最大のキーとその回数を返す。表が空なら `None`。
    ///
    /// 最大の回数を持つキーが複数あるときは、最小のキーを返す。時間計算量は `O(d)`。
    pub fn mode(&self) -> Option<(&K, usize)> {
        self.iter()
            .reduce(|best, entry| if entry.1 > best.1 { entry } else { best })
    }

    /// `(キー, 回数)` をキーの昇順に返す。各キーは 1 回だけ現れ、回数は 1 以上。
    pub fn iter(&self) -> impl Iterator<Item = (&K, usize)> {
        self.counts.iter().map(|(key, &count)| (key, count))
    }
}

impl<K: Ord> FromIterator<K> for CountTable<K> {
    /// 入力の各要素を [`add`](CountTable::add) した表を作る。構築は `O(n log d)`。
    fn from_iter<I: IntoIterator<Item = K>>(values: I) -> Self {
        let mut table = Self::new();
        table.extend(values);
        table
    }
}

impl<K: Ord> Extend<K> for CountTable<K> {
    fn extend<I: IntoIterator<Item = K>>(&mut self, values: I) {
        for value in values {
            self.add(value);
        }
    }
}

impl<K> IntoIterator for CountTable<K> {
    type Item = (K, usize);
    type IntoIter = btree_map::IntoIter<K, usize>;

    /// `(キー, 回数)` をキーの昇順に返す。
    fn into_iter(self) -> Self::IntoIter {
        self.counts.into_iter()
    }
}

/// `values` の各値の出現回数を数えた [`CountTable`] を返す。
///
/// `values` は有限とする。空入力は空の表。`n` 個の入力に対して `O(n log d)`。
pub fn count_table<K: Ord>(values: impl IntoIterator<Item = K>) -> CountTable<K> {
    values.into_iter().collect()
}

/// `0..size` の値の出現回数を数え、長さ `size` の `Vec` で返す。
///
/// `result[v]` が `values` 中の `v` の個数になる。`values` は有限とする。
/// 計算量は `n` 個の入力に対して `O(n + size)`。
///
/// # パニック
///
/// `values` に `size` 以上の値があればパニックする。
pub fn count_table_dense(values: impl IntoIterator<Item = usize>, size: usize) -> Vec<usize> {
    let mut counts = vec![0; size];
    for value in values {
        match counts.get_mut(value) {
            Some(count) => *count += 1,
            None => panic!("値 {value} が size = {size} 以上"),
        }
    }
    counts
}

/// イテレーターチェーンから出現回数を数えるための拡張トレイト。
pub trait CountTableExt: Iterator {
    /// イテレーターを消費して [`CountTable`] を返す。
    ///
    /// 前提条件と計算量は自由関数 [`count_table()`] と同じ。
    fn count_table(self) -> CountTable<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        count_table(self)
    }

    /// イテレーターを消費して、`0..size` の各値の個数を `Vec` で返す。
    ///
    /// 前提条件、パニック、計算量は自由関数 [`count_table_dense()`] と同じ。
    fn count_table_dense(self, size: usize) -> Vec<usize>
    where
        Self: Sized + Iterator<Item = usize>,
    {
        count_table_dense(self, size)
    }
}

impl<I: Iterator> CountTableExt for I {}

impl<K> crate::CollectionTypes for CountTable<K> {
    type Key = K;
    type Value = usize;
}

impl<K> crate::LenExt for CountTable<K> {
    fn len(&self) -> usize {
        self.counts.len()
    }
}

impl<K> crate::IsEmptyExt for CountTable<K> {
    fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }
}

impl<K: Ord> crate::HasKeyExt for CountTable<K> {
    fn has_key(&self, key: &K) -> bool {
        self.counts.contains_key(key)
    }
}

impl<K: Ord> crate::LookupExt for CountTable<K> {
    fn lookup(&self, key: &K) -> Option<&usize> {
        self.counts.get(key)
    }
}

impl<K> crate::EntriesExt for CountTable<K> {
    type KeyRef<'a>
        = &'a K
    where
        Self: 'a;

    fn entries(&self) -> impl Iterator<Item = (&K, &usize)> {
        self.counts.iter()
    }
}

impl<K: Ord> crate::SetExt for CountTable<K> {
    fn set(&mut self, key: K, value: usize) {
        if value == 0 {
            crate::EraseExt::erase(self, &key);
        } else {
            let old = self.counts.insert(key, value).unwrap_or(0);
            self.total = self.total - old + value;
        }
    }
}

impl<K: Ord> crate::AddAtExt for CountTable<K> {
    fn add_at(&mut self, key: K, delta: usize) {
        self.add_many(key, delta);
    }
}

impl<K: Ord> crate::InsertIfAbsentExt for CountTable<K> {
    fn insert_if_absent(&mut self, key: K, value: usize) -> bool {
        if value != 0 && crate::InsertIfAbsentExt::insert_if_absent(&mut self.counts, key, value) {
            self.total += value;
            true
        } else {
            false
        }
    }
}

impl<K: Ord> crate::EraseExt for CountTable<K> {
    fn erase(&mut self, key: &K) -> Option<usize> {
        let old = self.counts.remove(key)?;
        self.total -= old;
        Some(old)
    }
}

impl<K> crate::ClearExt for CountTable<K> {
    fn clear(&mut self) {
        self.counts.clear();
        self.total = 0;
    }
}

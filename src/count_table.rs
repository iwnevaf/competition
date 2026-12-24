use std::borrow::Borrow;
use std::collections::{BTreeMap, btree_map};

/// 値ごとの出現回数を数える表。キーの昇順に並ぶ。
///
/// 回数が 0 のキーは持たない。含まれないキーの回数は 0 とみなす。
///
/// - 作る: [`count_table`](fn@count_table)（列から）、[`new`](CountTable::new)（空の表）
/// - 更新: [`add`](CountTable::add)、[`add_many`](CountTable::add_many)、[`remove`](CountTable::remove)
/// - 照会: [`count`](CountTable::count)、[`total`](CountTable::total)、[`distinct`](CountTable::distinct)、
///   [`mode`](CountTable::mode)、[`iter`](CountTable::iter)
/// - トレイトのメソッド: `set`・`add_at`・`insert_if_absent`・`erase`・`clear`・`lookup`・`has_key`・`len`・`entries`。
///   `use competition::SetExt;` のように、操作ごとのトレイト（`EraseExt` など）か `use competition::*;` が要る
///
/// キーが `0..m` の小さい整数なら、配列で数える [`count_table_dense`] が速い。
///
/// ```
/// use competition::count_table;
/// let mut t = count_table([5, 1, 5, 3]);
/// assert_eq!(t.count(&5), 2);
/// assert_eq!(t.mode(), Some((&5, 2)));
/// t.add(1);
/// t.remove(&3);
/// assert_eq!((t.total(), t.distinct()), (4, 2));
/// ```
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
    /// 空の表を作る。どのキーの回数も 0。O(1)。
    pub fn new() -> Self {
        Self::default()
    }

    /// `key` の回数を 1 増やす。O(log d)（`d` はキーの種類数）。
    pub fn add(&mut self, key: K) {
        self.add_many(key, 1);
    }

    /// `key` の回数を `times` 増やす。0 なら何もしない。O(log d)（`d` はキーの種類数）。
    ///
    /// 回数の合計は `usize` に収まるものとする。
    pub fn add_many(&mut self, key: K, times: usize) {
        if times == 0 {
            return;
        }
        *self.counts.entry(key).or_insert(0) += times;
        self.total += times;
    }

    /// `key` の回数を 1 減らし、減らせたかを返す。回数が 0 なら何もせず `false`。O(log d)（`d` はキーの種類数）。
    ///
    /// 全件を消すには `erase`（`use competition::EraseExt;`）を使う。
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

    /// `key` の回数を返す。含まれなければ 0。O(log d)（`d` はキーの種類数）。
    pub fn count<Q>(&self, key: &Q) -> usize
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// すべてのキーの回数の合計を返す。O(1)。
    pub fn total(&self) -> usize {
        self.total
    }

    /// 回数が 1 以上のキーの種類数を返す。O(1)。
    pub fn distinct(&self) -> usize {
        self.counts.len()
    }

    /// 回数が 1 以上のキーがなければ `true` を返す。O(1)。
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    /// 回数が最大のキーと、その回数を返す。同数なら最小のキーを選ぶ。空なら `None`。O(d)（`d` はキーの種類数）。
    pub fn mode(&self) -> Option<(&K, usize)> {
        self.iter()
            .reduce(|best, entry| if entry.1 > best.1 { entry } else { best })
    }

    /// 回数が 1 以上のすべての `(キー, 回数)` を、キーの昇順に返す。全体で O(d)（`d` はキーの種類数）。
    pub fn iter(&self) -> impl Iterator<Item = (&K, usize)> {
        self.counts.iter().map(|(key, &count)| (key, count))
    }
}

impl<K: Ord> FromIterator<K> for CountTable<K> {
    /// 列の各値の出現回数を数えた表を作る。[`count_table`](fn@count_table) と同じ。
    fn from_iter<I: IntoIterator<Item = K>>(values: I) -> Self {
        let mut table = Self::new();
        table.extend(values);
        table
    }
}

impl<K: Ord> Extend<K> for CountTable<K> {
    /// 列の各値について、回数を 1 ずつ増やす。
    fn extend<I: IntoIterator<Item = K>>(&mut self, values: I) {
        for value in values {
            self.add(value);
        }
    }
}

impl<K> IntoIterator for CountTable<K> {
    type Item = (K, usize);
    type IntoIter = btree_map::IntoIter<K, usize>;

    /// 回数が 1 以上のすべての `(キー, 回数)` を、キーを所有してキーの昇順に返す。
    fn into_iter(self) -> Self::IntoIter {
        self.counts.into_iter()
    }
}

/// `values` の各値の出現回数を数えた表を返す。O(n log d)（`d` は値の種類数）。
///
/// ```
/// use competition::count_table;
/// let t = count_table(["a", "b", "a"]);
/// assert_eq!(t.count("a"), 2);
/// assert_eq!(t.count("c"), 0);
/// ```
pub fn count_table<K: Ord>(values: impl IntoIterator<Item = K>) -> CountTable<K> {
    values.into_iter().collect()
}

/// `0..size` の値の出現回数を、長さ `size` の配列で返す。`w[x]` が `x` の回数になる。O(n + size)。
///
/// `size` 以上の値があればパニックする。
///
/// ```
/// use competition::count_table_dense;
/// assert_eq!(count_table_dense([0, 2, 2, 1], 3), [1, 1, 2]);
/// ```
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

/// イテレータから `.count_table()`・`.count_table_dense(m)` を呼べるようにするトレイト。
pub trait CountTableExt: Iterator {
    /// 各値の出現回数を数えた [`CountTable`] を返す。O(n log d)（`d` は値の種類数）。
    fn count_table(self) -> CountTable<Self::Item>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        count_table(self)
    }

    /// `0..size` の値の出現回数を、長さ `size` の配列で返す。`size` 以上の値があればパニックする。O(n + size)。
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
    /// 回数が 1 以上のキーの種類数を返す。`distinct` と同じ。O(1)。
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
    /// `key` の回数が 1 以上かを返す。O(log d)（`d` はキーの種類数）。
    fn has_key(&self, key: &K) -> bool {
        self.counts.contains_key(key)
    }
}

impl<K: Ord> crate::LookupExt for CountTable<K> {
    /// `key` の回数を `Some` で返す。回数が 0 なら `None`。O(log d)（`d` はキーの種類数）。
    fn lookup(&self, key: &K) -> Option<&usize> {
        self.counts.get(key)
    }
}

impl<K> crate::EntriesExt for CountTable<K> {
    type KeyRef<'a>
        = &'a K
    where
        Self: 'a;

    /// 回数が 1 以上のすべての `(キー, 回数)` を、キーの昇順に返す。全体で O(d)（`d` はキーの種類数）。
    fn entries(&self) -> impl Iterator<Item = (&K, &usize)> {
        self.counts.iter()
    }
}

impl<K: Ord> crate::SetExt for CountTable<K> {
    /// `key` の回数を `value` に置き換える。0 ならキーを消す。O(log d)（`d` はキーの種類数）。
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
    /// `key` の回数を `delta` 増やす。`add_many` と同じ。O(log d)（`d` はキーの種類数）。
    fn add_at(&mut self, key: K, delta: usize) {
        self.add_many(key, delta);
    }
}

impl<K: Ord> crate::InsertIfAbsentExt for CountTable<K> {
    /// `key` の回数が 0 で、`value` が 1 以上なら、回数を `value` にして `true` を返す。
    ///
    /// それ以外は何もせず `false` を返す。O(log d)（`d` はキーの種類数）。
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
    /// `key` の全件を消し、消す前の回数を `Some` で返す。回数が 0 なら `None`。O(log d)（`d` はキーの種類数）。
    fn erase(&mut self, key: &K) -> Option<usize> {
        let old = self.counts.remove(key)?;
        self.total -= old;
        Some(old)
    }
}

impl<K> crate::ClearExt for CountTable<K> {
    /// すべてのキーを消して空にする。O(d)（`d` はキーの種類数）。
    fn clear(&mut self) {
        self.counts.clear();
        self.total = 0;
    }
}

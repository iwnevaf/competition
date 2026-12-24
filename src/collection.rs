use std::ops::RangeBounds;

/// 表では、列の操作と、値の型が対応しない更新が使えないことを確かめる。
///
/// ```
/// use competition::*;
/// use std::collections::{BTreeMap, HashMap};
/// struct Value;
/// let _ = (HashMap::<usize, Value>::new(), BTreeMap::<usize, Value>::new());
/// fn addatext<C: AddAtExt + ?Sized>() {}
/// addatext::<HashMap<usize, usize>>();
/// fn chminatext<C: ChminAtExt + ?Sized>() {}
/// chminatext::<HashMap<usize, usize>>();
/// fn chmaxatext<C: ChmaxAtExt + ?Sized>() {}
/// chmaxatext::<HashMap<usize, usize>>();
/// fn insertatext<C: InsertAtExt + ?Sized>() {}
/// insertatext::<Vec<usize>>();
/// fn popext<C: PopExt + ?Sized>() {}
/// popext::<Vec<usize>>();
/// fn pushext<C: PushExt + ?Sized>() {}
/// pushext::<Vec<usize>>();
/// fn removeatext<C: RemoveAtExt + ?Sized>() {}
/// removeatext::<Vec<usize>>();
/// fn swapext<C: SwapExt + ?Sized>() {}
/// swapext::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::BTreeMap<usize, usize>>();
/// ```
mod map;
/// 列では、表の操作と、値の型が対応しない更新が使えないこと、スライスは伸縮できないことを確かめる。
///
/// ```
/// use competition::*;
/// struct Value;
/// let _ = (Vec::<Value>::new(), &[] as &[Value]);
/// fn addatext<C: AddAtExt + ?Sized>() {}
/// addatext::<Vec<usize>>();
/// fn chminatext<C: ChminAtExt + ?Sized>() {}
/// chminatext::<Vec<usize>>();
/// fn chmaxatext<C: ChmaxAtExt + ?Sized>() {}
/// chmaxatext::<Vec<usize>>();
/// fn clearext<C: ClearExt + ?Sized>() {}
/// clearext::<Vec<usize>>();
/// fn pushext<C: PushExt + ?Sized>() {}
/// pushext::<Vec<usize>>();
/// fn popext<C: PopExt + ?Sized>() {}
/// popext::<Vec<usize>>();
/// fn insertatext<C: InsertAtExt + ?Sized>() {}
/// insertatext::<Vec<usize>>();
/// fn removeatext<C: RemoveAtExt + ?Sized>() {}
/// removeatext::<Vec<usize>>();
/// fn insertifabsentext<C: InsertIfAbsentExt + ?Sized>() {}
/// insertifabsentext::<std::collections::HashMap<usize, usize>>();
/// fn eraseext<C: EraseExt + ?Sized>() {}
/// eraseext::<std::collections::HashMap<usize, usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// struct Value;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// struct Value;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<Vec<Value>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// struct Value;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<[Value]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertIfAbsentExt;
/// fn require<C: InsertIfAbsentExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertIfAbsentExt;
/// fn require<C: InsertIfAbsentExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::EraseExt;
/// fn require<C: EraseExt + ?Sized>() {}
/// require::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::EraseExt;
/// fn require<C: EraseExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ClearExt;
/// fn require<C: ClearExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<[usize]>();
/// ```
mod sequence;
/// 集合では、値の更新と列の操作が使えないことを確かめる。
///
/// ```
/// use competition::*;
/// let _ = (std::collections::HashSet::<usize>::new(), std::collections::BTreeSet::<usize>::new());
/// fn addatext<C: AddAtExt + ?Sized>() {}
/// addatext::<Vec<usize>>();
/// fn chmaxatext<C: ChmaxAtExt + ?Sized>() {}
/// chmaxatext::<Vec<usize>>();
/// fn chminatext<C: ChminAtExt + ?Sized>() {}
/// chminatext::<Vec<usize>>();
/// fn insertatext<C: InsertAtExt + ?Sized>() {}
/// insertatext::<Vec<usize>>();
/// fn popext<C: PopExt + ?Sized>() {}
/// popext::<Vec<usize>>();
/// fn pushext<C: PushExt + ?Sized>() {}
/// pushext::<Vec<usize>>();
/// fn removeatext<C: RemoveAtExt + ?Sized>() {}
/// removeatext::<Vec<usize>>();
/// fn swapext<C: SwapExt + ?Sized>() {}
/// swapext::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::AddAtExt;
/// fn require<C: AddAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::HashSet<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<std::collections::BTreeSet<usize>>();
/// ```
mod set;

/// コレクションのキーと値の型。列のキーは 0 始まりの添字。
pub trait CollectionTypes {
    /// キーの型。列では 0 始まりの添字 `usize`。
    type Key;
    /// キーごとの値の型。集合では `bool`（常に `true`）、回数表では `usize`。
    type Value;
}

/// `a.len()` を呼べるようにするトレイト。
#[allow(clippy::len_without_is_empty)]
pub trait LenExt {
    /// 登録されているキーの個数を返す。列では長さ、回数表では回数が 1 以上のキーの個数。O(1)。
    fn len(&self) -> usize;
}

/// `a` に登録されているキーの個数を返す。[`LenExt::len`] と同じ。O(1)。
pub fn len<C: LenExt + ?Sized>(a: &C) -> usize {
    LenExt::len(a)
}

/// `a.is_empty()` を呼べるようにするトレイト。
pub trait IsEmptyExt {
    /// 登録されているキーがなければ `true` を返す。O(1)。
    fn is_empty(&self) -> bool;
}

/// `a` に登録されているキーがなければ `true` を返す。[`IsEmptyExt::is_empty`] と同じ。O(1)。
pub fn is_empty<C: IsEmptyExt + ?Sized>(a: &C) -> bool {
    IsEmptyExt::is_empty(a)
}

/// `a.has_key(&k)` を呼べるようにするトレイト。
pub trait HasKeyExt: CollectionTypes {
    /// `key` が登録済み（列では添字が範囲内）なら `true` を返す。
    /// `Vec`・スライス・`PrefixSums`・`SegmentTree`・`FenwickTree` は O(1)、
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn has_key(&self, key: &Self::Key) -> bool;
}

/// `k` が `a` に登録済み（列では添字が範囲内）かを返す。[`HasKeyExt::has_key`] と同じ。
pub fn has_key<C: HasKeyExt + ?Sized>(a: &C, k: &C::Key) -> bool {
    HasKeyExt::has_key(a, k)
}

/// `a.lookup(&k)` を呼べるようにするトレイト。
pub trait LookupExt: CollectionTypes {
    /// `key` の現在の値を `Some(&a[key])` で返す。未登録・範囲外なら `None`。
    /// 集合の登録値は `true`。
    /// `Vec`・スライス・`PrefixSums`・`SegmentTree`・`FenwickTree` は O(1)、
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn lookup(&self, key: &Self::Key) -> Option<&Self::Value>;
}

/// `a[k]` への参照を `Some` で返す。未登録・範囲外なら `None`。[`LookupExt::lookup`] と同じ。
pub fn lookup<'a, C: LookupExt + ?Sized>(a: &'a C, k: &C::Key) -> Option<&'a C::Value> {
    LookupExt::lookup(a, k)
}

/// `a.entries()` を呼べるようにするトレイト。
pub trait EntriesExt: CollectionTypes {
    /// 列は添字を生成し、他の型は格納済みのキーを借用する。
    type KeyRef<'a>: std::borrow::Borrow<Self::Key>
    where
        Self: 'a;
    /// 登録されているすべての `(キー, 値)` を返す。列は添字の昇順、ハッシュ表は順不同、他はキーの昇順。
    ///
    /// 全体の走査は O(n)（ハッシュ表では容量に比例する）。
    fn entries(&self) -> impl Iterator<Item = (Self::KeyRef<'_>, &Self::Value)> + '_;
}

/// `a` に登録されているすべての `(キー, 値)` を返す。[`EntriesExt::entries`] と同じ。
pub fn entries<'a, C: EntriesExt + ?Sized>(
    a: &'a C,
) -> impl Iterator<Item = (C::KeyRef<'a>, &'a C::Value)> + 'a {
    EntriesExt::entries(a)
}

/// 区間の指定を、長さ `len` の列の半開区間 `(start, end)` に直す。不正な区間はパニックする。
pub(crate) fn resolve_range(range: impl RangeBounds<usize>, len: usize) -> (usize, usize) {
    let start = match range.start_bound() {
        std::ops::Bound::Included(&i) => i,
        std::ops::Bound::Excluded(&i) => i.checked_add(1).expect("区間の始点が大きすぎます"),
        std::ops::Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        std::ops::Bound::Included(&i) => i.checked_add(1).expect("区間の終点が大きすぎます"),
        std::ops::Bound::Excluded(&i) => i,
        std::ops::Bound::Unbounded => len,
    };
    assert!(start <= end && end <= len, "不正な区間です");
    (start, end)
}

/// 区間を集約できる列。`PrefixSums`・`SegmentTree`・`FenwickTree` を、型を限定せずに受け取るときの条件に使う。
pub trait FoldExt: CollectionTypes<Key = usize> {
    /// 区間 `l..r` の要素を左から順に演算した値 `a[l] · a[l+1] · … · a[r-1]` を返す（`·` はデータ構造に渡した演算）。
    ///
    /// 空の区間では単位元を返す。`..`・`l..`・`..=r` なども使える。`l > r` か `r` が長さを超えるとパニックする。
    /// `..=usize::MAX` のように、半開区間に直すと添字があふれる範囲でもパニックする。
    /// `PrefixSums` は O(1)、`SegmentTree`・`FenwickTree` は O(log n)。
    fn fold(&self, range: impl RangeBounds<usize>) -> Self::Value;
}

/// 区間 `range` の要素を左から順に演算した値 `a[l] · a[l+1] · … · a[r-1]` を返す。[`FoldExt::fold`] と同じ。
///
/// ```
/// use competition::*;
/// let a = PrefixSums::from_unsigned([2_u64, 3, 5]);
/// assert_eq!(collection::fold(&a, 1..), 8);
/// ```
pub fn fold<C: FoldExt + ?Sized>(a: &C, range: impl RangeBounds<usize>) -> C::Value {
    FoldExt::fold(a, range)
}

/// `a.set(k, v)` を呼べるようにするトレイト。
pub trait SetExt: CollectionTypes {
    /// `a[key] ← value`。`key` の値を `value` に置き換える。
    /// Map は 0 や `false` も登録し、集合の `false` と回数表の 0 は登録を消す。
    /// 回数表は総数が `usize` に収まること。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn set(&mut self, key: Self::Key, value: Self::Value);
}

/// `a[k] ← v`。`k` の値を `v` に置き換える。[`SetExt::set`] と同じ。
pub fn set<C: SetExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) {
    SetExt::set(a, k, v)
}

/// `a.add_at(k, d)` を呼べるようにするトレイト。
pub trait AddAtExt: CollectionTypes {
    /// `a[key] ← a[key] + delta`。`key` の値に `delta` を加える。
    /// 未登録の Map は増分をそのまま登録する。
    /// 回数表は 0 件を無視し、総数が `usize` に収まること。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap`・`CountTable` は O(log n)。
    fn add_at(&mut self, key: Self::Key, delta: Self::Value);
}

/// `a[k] ← a[k] + delta`。`k` の値に `delta` を加える。[`AddAtExt::add_at`] と同じ。
pub fn add_at<C: AddAtExt + ?Sized>(a: &mut C, k: C::Key, delta: C::Value) {
    AddAtExt::add_at(a, k, delta)
}

/// `a.chmin_at(k, v)` を呼べるようにするトレイト。
pub trait ChminAtExt: CollectionTypes {
    /// `value < a[key]` のときだけ `a[key] ← value` とし、置き換えたら `true` を返す。
    /// 未登録の Map には `value` を挿入して `true` を返す。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap` は O(log n)。
    fn chmin_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// `v < a[k]` のときだけ `a[k] ← v` とし、置き換えたかを返す。[`ChminAtExt::chmin_at`] と同じ。
pub fn chmin_at<C: ChminAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    ChminAtExt::chmin_at(a, k, v)
}

/// `a.chmax_at(k, v)` を呼べるようにするトレイト。
pub trait ChmaxAtExt: CollectionTypes {
    /// `value > a[key]` のときだけ `a[key] ← value` とし、置き換えたら `true` を返す。
    /// 未登録の Map には `value` を挿入して `true` を返す。
    /// 列の範囲外は変更前にパニックする。
    /// `Vec`・スライスは O(1)、ハッシュ表は期待償却 O(1)、
    /// `SegmentTree`・`FenwickTree`・`BTreeMap` は O(log n)。
    fn chmax_at(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// `v > a[k]` のときだけ `a[k] ← v` とし、置き換えたかを返す。[`ChmaxAtExt::chmax_at`] と同じ。
pub fn chmax_at<C: ChmaxAtExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    ChmaxAtExt::chmax_at(a, k, v)
}

/// `a.swap(i, j)` を呼べるようにするトレイト。
pub trait SwapExt: CollectionTypes<Key = usize> {
    /// `a[i]` と `a[j]` の値を交換する。
    /// 同じ位置なら何もせず、どちらかが範囲外なら変更前にパニックする。
    /// `Vec`・スライスは O(1)、`SegmentTree`・`FenwickTree` は O(log n)。
    fn swap(&mut self, i: usize, j: usize);
}

/// `a[i]` と `a[j]` の値を入れ替える。[`SwapExt::swap`] と同じ。変数どうしの交換は `std::mem::swap`。
pub fn swap<C: SwapExt + ?Sized>(a: &mut C, i: usize, j: usize) {
    SwapExt::swap(a, i, j)
}

/// `a.insert_if_absent(k, v)` を呼べるようにするトレイト。
pub trait InsertIfAbsentExt: CollectionTypes {
    /// `key` が未登録なら `set(key, value)` と同じ代入をし、新しく登録したかを返す。登録済みなら何もしない。
    ///
    /// 集合の `false` と回数表の 0 は、登録せずに `false` を返す。
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn insert_if_absent(&mut self, key: Self::Key, value: Self::Value) -> bool;
}

/// `k` が未登録なら `a[k] ← v` とし、新しく登録したかを返す。[`InsertIfAbsentExt::insert_if_absent`] と同じ。
pub fn insert_if_absent<C: InsertIfAbsentExt + ?Sized>(a: &mut C, k: C::Key, v: C::Value) -> bool {
    InsertIfAbsentExt::insert_if_absent(a, k, v)
}

/// `a.erase(&k)` を呼べるようにするトレイト。
pub trait EraseExt: CollectionTypes {
    /// `key` の登録を消し、消す前の値を `Some` で返す。未登録なら `None`。
    ///
    /// 集合では `Some(true)`、回数表では全件を消して元の回数を返す。
    /// ハッシュ表は期待償却 O(1)、`BTreeMap`・`BTreeSet`・`CountTable` は O(log n)。
    fn erase(&mut self, key: &Self::Key) -> Option<Self::Value>;
}

/// `k` の登録を消し、消す前の値を `Some` で返す。未登録なら `None`。[`EraseExt::erase`] と同じ。
pub fn erase<C: EraseExt + ?Sized>(a: &mut C, k: &C::Key) -> Option<C::Value> {
    EraseExt::erase(a, k)
}

/// `a.clear()` を呼べるようにするトレイト。
pub trait ClearExt {
    /// 登録をすべて消して空にする。列の長さや、回数表の回数の合計も 0 になる。O(n)（ハッシュ表では容量に比例する）。
    fn clear(&mut self);
}

/// `a` の登録をすべて消して空にする。[`ClearExt::clear`] と同じ。
pub fn clear<C: ClearExt + ?Sized>(a: &mut C) {
    ClearExt::clear(a)
}

/// `a.push(v)` を、`Vec` に限らない型に対して呼べるようにするトレイト。
pub trait PushExt: CollectionTypes<Key = usize> {
    /// 末尾に `value` を加える。償却 O(1)。
    fn push(&mut self, value: Self::Value);
}

/// `a` の末尾に `v` を加える。[`PushExt::push`] と同じ。償却 O(1)。
pub fn push<C: PushExt + ?Sized>(a: &mut C, v: C::Value) {
    PushExt::push(a, v)
}

/// `a.pop()` を、`Vec` に限らない型に対して呼べるようにするトレイト。
pub trait PopExt: CollectionTypes<Key = usize> {
    /// 末尾の要素を取り除き、その値を `Some` で返す。空なら `None`。O(1)。
    fn pop(&mut self) -> Option<Self::Value>;
}

/// `a` の末尾の要素を取り除き、その値を `Some` で返す。空なら `None`。[`PopExt::pop`] と同じ。O(1)。
pub fn pop<C: PopExt + ?Sized>(a: &mut C) -> Option<C::Value> {
    PopExt::pop(a)
}

/// `a.insert_at(i, v)` を呼べるようにするトレイト。
pub trait InsertAtExt: CollectionTypes<Key = usize> {
    /// 位置 `index` に `value` を入れ、`index` 以降の要素を 1 つずつ右にずらす。
    ///
    /// `index == len()` なら末尾に加える。`index > len()` なら、何も変えずにパニックする。O(n)。
    fn insert_at(&mut self, index: usize, value: Self::Value);
}

/// `a` の位置 `i` に `v` を入れ、`i` 以降を 1 つずつ右にずらす。[`InsertAtExt::insert_at`] と同じ。O(n)。
pub fn insert_at<C: InsertAtExt + ?Sized>(a: &mut C, i: usize, v: C::Value) {
    InsertAtExt::insert_at(a, i, v)
}

/// `a.remove_at(i)` を呼べるようにするトレイト。
pub trait RemoveAtExt: CollectionTypes<Key = usize> {
    /// 位置 `index` の要素を取り除いて返し、後ろの要素を 1 つずつ左に詰める。
    ///
    /// `index >= len()` なら、何も変えずにパニックする。O(n)。
    fn remove_at(&mut self, index: usize) -> Self::Value;
}

/// `a` の位置 `i` の要素を取り除いて返し、後ろを 1 つずつ左に詰める。[`RemoveAtExt::remove_at`] と同じ。O(n)。
pub fn remove_at<C: RemoveAtExt + ?Sized>(a: &mut C, i: usize) -> C::Value {
    RemoveAtExt::remove_at(a, i)
}

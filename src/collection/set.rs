use super::*;
use std::collections::{BTreeSet, HashSet};
use std::hash::{BuildHasher, Hash};

macro_rules! impl_set {
    ($set:ident, [$($bounds:tt)+] $(, $s:ident)?) => {
        impl<K $(, $s)?> CollectionTypes for $set<K $(, $s)?> {
            type Key = K;
            type Value = bool;
        }

        impl<K $(, $s)?> LenExt for $set<K $(, $s)?> {
            /// 要素の個数を返す。O(1)。
            fn len(&self) -> usize {
                $set::len(self)
            }
        }

        impl<K $(, $s)?> IsEmptyExt for $set<K $(, $s)?> {
            /// 要素がなければ `true` を返す。O(1)。
            fn is_empty(&self) -> bool {
                $set::is_empty(self)
            }
        }

        impl<K $(, $s)?> EntriesExt for $set<K $(, $s)?> {
            type KeyRef<'a> = &'a K where Self: 'a;

            /// すべての要素を `(要素, true)` の形で返す。`BTreeSet` は昇順、`HashSet` は順不同。
            ///
            /// 全体の走査は O(n)（`HashSet` では確保している容量に比例する）。
            fn entries(&self) -> impl Iterator<Item = (&K, &bool)> {
                self.iter().map(|key| (key, &true))
            }
        }

        impl<K $(, $s)?> ClearExt for $set<K $(, $s)?> {
            /// 要素をすべて消して空にする。O(n)（`n` は要素の個数。ハッシュ表では確保している容量）。
            fn clear(&mut self) {
                $set::clear(self);
            }
        }

        impl<K $(, $s)?> HasKeyExt for $set<K $(, $s)?> where $($bounds)+ {
            /// `key` が含まれるかを返す。`HashSet` は期待 O(1)、`BTreeSet` は O(log n)。
            fn has_key(&self, key: &K) -> bool {
                self.contains(key)
            }
        }

        impl<K $(, $s)?> LookupExt for $set<K $(, $s)?> where $($bounds)+ {
            /// `key` が含まれるなら `Some(&true)`、含まれなければ `None` を返す。`HashSet` は期待 O(1)、`BTreeSet` は O(log n)。
            fn lookup(&self, key: &K) -> Option<&bool> {
                self.contains(key).then_some(&true)
            }
        }

        impl<K $(, $s)?> SetExt for $set<K $(, $s)?> where $($bounds)+ {
            /// `value` が `true` なら `key` を加え、`false` なら `key` を取り除く。
            ///
            /// `HashSet` は期待償却 O(1)、`BTreeSet` は O(log n)。
            fn set(&mut self, key: K, value: bool) {
                if value {
                    self.insert(key);
                } else {
                    self.remove(&key);
                }
            }
        }

        impl<K $(, $s)?> InsertIfAbsentExt for $set<K $(, $s)?> where $($bounds)+ {
            /// `value` が `true` で、`key` が含まれていなければ加えて `true` を返す。それ以外は何もせず `false` を返す。
            ///
            /// `HashSet` は期待償却 O(1)、`BTreeSet` は O(log n)。
            fn insert_if_absent(&mut self, key: K, value: bool) -> bool {
                value && self.insert(key)
            }
        }

        impl<K $(, $s)?> EraseExt for $set<K $(, $s)?> where $($bounds)+ {
            /// `key` を取り除き、含まれていたら `Some(true)` を返す。なければ `None`。`HashSet` は期待 O(1)、`BTreeSet` は O(log n)。
            fn erase(&mut self, key: &K) -> Option<bool> {
                self.remove(key).then_some(true)
            }
        }
    };
}

impl_set!(BTreeSet, [K: Ord]);
impl_set!(HashSet, [K: Hash + Eq, S: BuildHasher], S);

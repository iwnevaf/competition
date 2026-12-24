use super::*;
use std::collections::{BTreeMap, HashMap, btree_map, hash_map};
use std::hash::{BuildHasher, Hash};
use std::ops::AddAssign;

macro_rules! impl_map {
    ($map:ident, $module:ident, [$($bounds:tt)+] $(, $s:ident)?) => {
        impl<K, V $(, $s)?> CollectionTypes for $map<K, V $(, $s)?> {
            type Key = K;
            type Value = V;
        }

        impl<K, V $(, $s)?> LenExt for $map<K, V $(, $s)?> {
            /// 登録されているキーの個数を返す。O(1)。
            fn len(&self) -> usize {
                $map::len(self)
            }
        }

        impl<K, V $(, $s)?> IsEmptyExt for $map<K, V $(, $s)?> {
            /// 登録されているキーがなければ `true` を返す。O(1)。
            fn is_empty(&self) -> bool {
                $map::is_empty(self)
            }
        }

        impl<K, V $(, $s)?> EntriesExt for $map<K, V $(, $s)?> {
            type KeyRef<'a> = &'a K where Self: 'a;

            /// すべての `(キー, 値)` を返す。`BTreeMap` はキーの昇順、`HashMap` は順不同。
            ///
            /// 全体の走査は O(n)（`HashMap` では確保している容量に比例する）。
            fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
                self.iter()
            }
        }

        impl<K, V $(, $s)?> ClearExt for $map<K, V $(, $s)?> {
            /// 登録をすべて消して空にする。O(n)（`n` は要素の個数。ハッシュ表では確保している容量）。
            fn clear(&mut self) {
                $map::clear(self);
            }
        }

        impl<K, V $(, $s)?> HasKeyExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `key` が登録済みかを返す。`HashMap` は期待 O(1)、`BTreeMap` は O(log n)。
            fn has_key(&self, key: &K) -> bool {
                self.contains_key(key)
            }
        }

        impl<K, V $(, $s)?> LookupExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `key` の値への参照を `Some` で返す。未登録なら `None`。`HashMap` は期待 O(1)、`BTreeMap` は O(log n)。
            fn lookup(&self, key: &K) -> Option<&V> {
                self.get(key)
            }
        }

        impl<K, V $(, $s)?> SetExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `a[key] ← value`。未登録なら登録し、登録済みなら値だけを置き換える。
            ///
            /// `HashMap` は期待償却 O(1)、`BTreeMap` は O(log n)。
            fn set(&mut self, key: K, value: V) {
                self.insert(key, value);
            }
        }

        impl<K, V: AddAssign $(, $s)?> AddAtExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `a[key] ← a[key] + delta`。未登録なら `delta` を登録する。
            ///
            /// `HashMap` は期待償却 O(1)、`BTreeMap` は O(log n)。
            fn add_at(&mut self, key: K, delta: V) {
                match self.entry(key) {
                    $module::Entry::Occupied(mut entry) => *entry.get_mut() += delta,
                    $module::Entry::Vacant(entry) => { entry.insert(delta); }
                }
            }
        }

        impl<K, V: PartialOrd $(, $s)?> ChminAtExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `value < a[key]` か、`key` が未登録なら `a[key] ← value` とし、`true` を返す。
            ///
            /// `HashMap` は期待償却 O(1)、`BTreeMap` は O(log n)。
            fn chmin_at(&mut self, key: K, value: V) -> bool {
                match self.entry(key) {
                    $module::Entry::Occupied(mut entry) => crate::chmin(entry.get_mut(), value),
                    $module::Entry::Vacant(entry) => {
                        entry.insert(value);
                        true
                    }
                }
            }
        }

        impl<K, V: PartialOrd $(, $s)?> ChmaxAtExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `value > a[key]` か、`key` が未登録なら `a[key] ← value` とし、`true` を返す。
            ///
            /// `HashMap` は期待償却 O(1)、`BTreeMap` は O(log n)。
            fn chmax_at(&mut self, key: K, value: V) -> bool {
                match self.entry(key) {
                    $module::Entry::Occupied(mut entry) => crate::chmax(entry.get_mut(), value),
                    $module::Entry::Vacant(entry) => {
                        entry.insert(value);
                        true
                    }
                }
            }
        }

        impl<K, V $(, $s)?> InsertIfAbsentExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `key` が未登録なら `value` を登録して `true` を返す。登録済みなら何もせず `false` を返す。
            ///
            /// `HashMap` は期待償却 O(1)、`BTreeMap` は O(log n)。
            fn insert_if_absent(&mut self, key: K, value: V) -> bool {
                if let $module::Entry::Vacant(entry) = self.entry(key) {
                    entry.insert(value);
                    true
                } else {
                    false
                }
            }
        }

        impl<K, V $(, $s)?> EraseExt for $map<K, V $(, $s)?> where $($bounds)+ {
            /// `key` を消し、消す前の値を `Some` で返す。未登録なら `None`。`HashMap` は期待 O(1)、`BTreeMap` は O(log n)。
            fn erase(&mut self, key: &K) -> Option<V> {
                self.remove(key)
            }
        }
    };
}

impl_map!(BTreeMap, btree_map, [K: Ord]);
impl_map!(HashMap, hash_map, [K: Hash + Eq, S: BuildHasher], S);

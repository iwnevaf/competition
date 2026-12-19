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
            fn len(&self) -> usize {
                $set::len(self)
            }
        }

        impl<K $(, $s)?> IsEmptyExt for $set<K $(, $s)?> {
            fn is_empty(&self) -> bool {
                $set::is_empty(self)
            }
        }

        impl<K $(, $s)?> EntriesExt for $set<K $(, $s)?> {
            type KeyRef<'a> = &'a K where Self: 'a;

            fn entries(&self) -> impl Iterator<Item = (&K, &bool)> {
                self.iter().map(|key| (key, &true))
            }
        }

        impl<K $(, $s)?> ClearExt for $set<K $(, $s)?> {
            fn clear(&mut self) {
                $set::clear(self);
            }
        }

        impl<K $(, $s)?> HasKeyExt for $set<K $(, $s)?> where $($bounds)+ {
            fn has_key(&self, key: &K) -> bool {
                self.contains(key)
            }
        }

        impl<K $(, $s)?> LookupExt for $set<K $(, $s)?> where $($bounds)+ {
            fn lookup(&self, key: &K) -> Option<&bool> {
                self.contains(key).then_some(&true)
            }
        }

        impl<K $(, $s)?> SetExt for $set<K $(, $s)?> where $($bounds)+ {
            fn set(&mut self, key: K, value: bool) {
                if value {
                    self.insert(key);
                } else {
                    self.remove(&key);
                }
            }
        }

        impl<K $(, $s)?> InsertIfAbsentExt for $set<K $(, $s)?> where $($bounds)+ {
            fn insert_if_absent(&mut self, key: K, value: bool) -> bool {
                value && self.insert(key)
            }
        }

        impl<K $(, $s)?> EraseExt for $set<K $(, $s)?> where $($bounds)+ {
            fn erase(&mut self, key: &K) -> Option<bool> {
                self.remove(key).then_some(true)
            }
        }
    };
}

impl_set!(BTreeSet, [K: Ord]);
impl_set!(HashSet, [K: Hash + Eq, S: BuildHasher], S);

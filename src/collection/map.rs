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
            fn len(&self) -> usize {
                $map::len(self)
            }
        }

        impl<K, V $(, $s)?> IsEmptyExt for $map<K, V $(, $s)?> {
            fn is_empty(&self) -> bool {
                $map::is_empty(self)
            }
        }

        impl<K, V $(, $s)?> EntriesExt for $map<K, V $(, $s)?> {
            type KeyRef<'a> = &'a K where Self: 'a;

            fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
                self.iter()
            }
        }

        impl<K, V $(, $s)?> ClearExt for $map<K, V $(, $s)?> {
            fn clear(&mut self) {
                $map::clear(self);
            }
        }

        impl<K, V $(, $s)?> HasKeyExt for $map<K, V $(, $s)?> where $($bounds)+ {
            fn has_key(&self, key: &K) -> bool {
                self.contains_key(key)
            }
        }

        impl<K, V $(, $s)?> LookupExt for $map<K, V $(, $s)?> where $($bounds)+ {
            fn lookup(&self, key: &K) -> Option<&V> {
                self.get(key)
            }
        }

        impl<K, V $(, $s)?> SetExt for $map<K, V $(, $s)?> where $($bounds)+ {
            fn set(&mut self, key: K, value: V) {
                self.insert(key, value);
            }
        }

        impl<K, V: AddAssign $(, $s)?> AddAtExt for $map<K, V $(, $s)?> where $($bounds)+ {
            fn add_at(&mut self, key: K, delta: V) {
                match self.entry(key) {
                    $module::Entry::Occupied(mut entry) => *entry.get_mut() += delta,
                    $module::Entry::Vacant(entry) => { entry.insert(delta); }
                }
            }
        }

        impl<K, V: PartialOrd $(, $s)?> ChminAtExt for $map<K, V $(, $s)?> where $($bounds)+ {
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
            fn erase(&mut self, key: &K) -> Option<V> {
                self.remove(key)
            }
        }
    };
}

impl_map!(BTreeMap, btree_map, [K: Ord]);
impl_map!(HashMap, hash_map, [K: Hash + Eq, S: BuildHasher], S);

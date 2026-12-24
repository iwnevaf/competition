use super::*;
use std::ops::AddAssign;

macro_rules! impl_sequence {
    ($seq:ty) => {
        impl<T> CollectionTypes for $seq {
            type Key = usize;
            type Value = T;
        }

        impl<T> LenExt for $seq {
            /// 長さを返す。O(1)。
            fn len(&self) -> usize {
                <$seq>::len(self)
            }
        }

        impl<T> IsEmptyExt for $seq {
            /// 長さが 0 なら `true` を返す。O(1)。
            fn is_empty(&self) -> bool {
                <$seq>::is_empty(self)
            }
        }

        impl<T> HasKeyExt for $seq {
            /// `key` が添字の範囲 `0..len()` にあるかを返す。値を探す `contains` とは違う。O(1)。
            fn has_key(&self, key: &usize) -> bool {
                *key < self.len()
            }
        }

        impl<T> LookupExt for $seq {
            /// `a[key]` への参照を `Some` で返す。範囲外なら `None`。O(1)。
            fn lookup(&self, key: &usize) -> Option<&T> {
                self.get(*key)
            }
        }

        impl<T> EntriesExt for $seq {
            type KeyRef<'a>
                = usize
            where
                Self: 'a;

            /// `(添字, 要素への参照)` を添字の昇順に返す。全体の走査は O(n)。
            fn entries(&self) -> impl Iterator<Item = (usize, &T)> {
                self.iter().enumerate()
            }
        }

        impl<T> SetExt for $seq {
            /// `a[key] ← value`。範囲外ならパニックする。O(1)。
            fn set(&mut self, key: usize, value: T) {
                self[key] = value;
            }
        }

        impl<T: AddAssign> AddAtExt for $seq {
            /// `a[key] ← a[key] + delta`。範囲外ならパニックする。O(1)。
            fn add_at(&mut self, key: usize, delta: T) {
                self[key] += delta;
            }
        }

        impl<T: PartialOrd> ChminAtExt for $seq {
            /// `value < a[key]` のときだけ `a[key] ← value` とし、置き換えたかを返す。範囲外ならパニックする。O(1)。
            fn chmin_at(&mut self, key: usize, value: T) -> bool {
                crate::chmin(&mut self[key], value)
            }
        }

        impl<T: PartialOrd> ChmaxAtExt for $seq {
            /// `value > a[key]` のときだけ `a[key] ← value` とし、置き換えたかを返す。範囲外ならパニックする。O(1)。
            fn chmax_at(&mut self, key: usize, value: T) -> bool {
                crate::chmax(&mut self[key], value)
            }
        }

        impl<T> SwapExt for $seq {
            /// `a[i]` と `a[j]` を入れ替える。範囲外ならパニックする。O(1)。
            fn swap(&mut self, i: usize, j: usize) {
                <[T]>::swap(self, i, j);
            }
        }
    };
}

impl_sequence!(Vec<T>);
impl_sequence!([T]);

impl<T> ClearExt for Vec<T> {
    /// 長さを 0 にする。O(n)（`n` は要素の個数）。
    fn clear(&mut self) {
        Vec::clear(self);
    }
}

impl<T> PushExt for Vec<T> {
    /// 末尾に `value` を加える。償却 O(1)。
    fn push(&mut self, value: T) {
        Vec::push(self, value);
    }
}

impl<T> PopExt for Vec<T> {
    /// 末尾の要素を取り除き、`Some` で返す。空なら `None`。O(1)。
    fn pop(&mut self) -> Option<T> {
        Vec::pop(self)
    }
}

impl<T> InsertAtExt for Vec<T> {
    /// 位置 `index` に `value` を入れ、`index` 以降を 1 つずつ右にずらす。`index > len()` ならパニックする。O(n)。
    fn insert_at(&mut self, index: usize, value: T) {
        self.insert(index, value);
    }
}

impl<T> RemoveAtExt for Vec<T> {
    /// 位置 `index` の要素を取り除いて返し、後ろを 1 つずつ左に詰める。範囲外ならパニックする。O(n)。
    fn remove_at(&mut self, index: usize) -> T {
        self.remove(index)
    }
}

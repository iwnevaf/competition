use super::*;
use std::ops::AddAssign;

macro_rules! impl_sequence {
    ($seq:ty) => {
        impl<T> CollectionTypes for $seq {
            type Key = usize;
            type Value = T;
        }

        impl<T> LenExt for $seq {
            fn len(&self) -> usize {
                <$seq>::len(self)
            }
        }

        impl<T> IsEmptyExt for $seq {
            fn is_empty(&self) -> bool {
                <$seq>::is_empty(self)
            }
        }

        impl<T> HasKeyExt for $seq {
            fn has_key(&self, key: &usize) -> bool {
                *key < self.len()
            }
        }

        impl<T> LookupExt for $seq {
            fn lookup(&self, key: &usize) -> Option<&T> {
                self.get(*key)
            }
        }

        impl<T> EntriesExt for $seq {
            type KeyRef<'a>
                = usize
            where
                Self: 'a;

            fn entries(&self) -> impl Iterator<Item = (usize, &T)> {
                self.iter().enumerate()
            }
        }

        impl<T> SetExt for $seq {
            fn set(&mut self, key: usize, value: T) {
                self[key] = value;
            }
        }

        impl<T: AddAssign> AddAtExt for $seq {
            fn add_at(&mut self, key: usize, delta: T) {
                self[key] += delta;
            }
        }

        impl<T: PartialOrd> ChminAtExt for $seq {
            fn chmin_at(&mut self, key: usize, value: T) -> bool {
                crate::chmin(&mut self[key], value)
            }
        }

        impl<T: PartialOrd> ChmaxAtExt for $seq {
            fn chmax_at(&mut self, key: usize, value: T) -> bool {
                crate::chmax(&mut self[key], value)
            }
        }

        impl<T> SwapExt for $seq {
            fn swap(&mut self, i: usize, j: usize) {
                <[T]>::swap(self, i, j);
            }
        }
    };
}

impl_sequence!(Vec<T>);
impl_sequence!([T]);

impl<T> ClearExt for Vec<T> {
    fn clear(&mut self) {
        Vec::clear(self);
    }
}

impl<T> PushExt for Vec<T> {
    fn push(&mut self, value: T) {
        Vec::push(self, value);
    }
}

impl<T> PopExt for Vec<T> {
    fn pop(&mut self) -> Option<T> {
        Vec::pop(self)
    }
}

impl<T> InsertAtExt for Vec<T> {
    fn insert_at(&mut self, index: usize, value: T) {
        self.insert(index, value);
    }
}

impl<T> RemoveAtExt for Vec<T> {
    fn remove_at(&mut self, index: usize) -> T {
        self.remove(index)
    }
}

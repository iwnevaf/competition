use competition::{FoldExt, Monoid, collection};
use std::fmt::Debug;
use std::ops::Bound::{Excluded, Included, Unbounded};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// 全区間を左からの畳み込みと照合する。要素を保持しない実装にも適用できる。
pub fn check_fold_contract<C, M>(a: &C, m: &M, values: &[M::Value])
where
    C: FoldExt<Value = M::Value> + ?Sized,
    M: Monoid,
    M::Value: PartialEq + Debug,
{
    let n = values.len();
    for l in 0..=n {
        for r in l..=n {
            let expected = values[l..r]
                .iter()
                .fold(m.identity(), |acc, v| m.op(&acc, v));
            macro_rules! check {
                ($range:expr) => {{
                    let range = $range;
                    assert_eq!(
                        a.fold(range.clone()),
                        expected,
                        "range={range:?} values={values:?}"
                    );
                    assert_eq!(
                        collection::fold(a, range.clone()),
                        expected,
                        "range={range:?} values={values:?}"
                    );
                }};
            }
            check!(l..r);
            if r > 0 {
                check!(l..=r - 1);
            }
            if l == 0 {
                check!(..r);
                if r > 0 {
                    check!(..=r - 1);
                }
            } else {
                check!((Excluded(l - 1), Excluded(r)));
                check!((Excluded(l - 1), Included(r - 1)));
            }
            if r == n {
                check!(l..);
                if l == 0 {
                    check!(..);
                }
            }
        }
    }

    for range in [
        (Included(1), Excluded(0)),
        (Unbounded, Excluded(n + 1)),
        (Included(n + 1), Unbounded),
        (Unbounded, Included(usize::MAX)),
        (Excluded(usize::MAX), Unbounded),
    ] {
        assert!(
            catch_unwind(AssertUnwindSafe(|| a.fold(range))).is_err(),
            "range={range:?}"
        );
        assert!(
            catch_unwind(AssertUnwindSafe(|| collection::fold(a, range))).is_err(),
            "range={range:?}"
        );
    }
}

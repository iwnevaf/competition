//! 競技プログラミング用のアルゴリズムライブラリ。

mod prefix_sums;
mod union_find;

pub use prefix_sums::{PrefixSumsExt, prefix_sums};
pub use union_find::UnionFind;

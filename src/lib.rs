//! 競技プログラミング用のアルゴリズムライブラリ。

mod binary_search;
mod coordinate_compression;
mod count_table;
mod prefix_sums;
mod union_find;

pub use binary_search::{BinarySearchInteger, BinarySearchRangeExt, first_true, last_true};
pub use coordinate_compression::{CoordinateCompression, CoordinateCompressionExt, compress};
pub use count_table::{CountTable, CountTableExt, count_table, count_table_dense};
pub use prefix_sums::{PrefixSumsExt, prefix_sums};
pub use union_find::UnionFind;

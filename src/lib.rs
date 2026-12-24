//! 競技プログラミング用のアルゴリズムライブラリ。

mod algebra;
mod binary_power;
mod binary_search;
mod breadth_first_search;
mod chmin_chmax;
/// コレクションの操作別トレイトと、各操作に対応する自由関数。
///
/// ```compile_fail,E0425
/// use competition::*;
/// swap(&mut [1, 2][..], 0, 1);
/// ```
///
/// ```
/// use competition::*;
/// collection::swap(&mut [1, 2][..], 0, 1);
/// ```
pub mod collection;
mod coordinate_compression;
mod count_table;
mod depth_first_search;
mod dijkstra;
mod display_line;
mod fenwick_tree;
mod graph;
/// 長方形の盤面 [`Grid`] と近傍の種類 [`Dirs`]、座標型 [`grid::Pos`]、盤面操作の自由関数。
///
/// ```compile_fail,E0425
/// use competition::*;
/// let board = Grid::from_vec(1, 2, vec![1, 2]);
/// let _ = transpose(&board);
/// ```
///
/// ```
/// use competition::*;
/// let board = Grid::from_vec(1, 2, vec![1, 2]);
/// assert_eq!(grid::transpose(&board), Grid::from_vec(2, 1, vec![1, 2]));
/// ```
pub mod grid;
mod index_or_minus_one;
mod integer;
mod min_max;
mod monoid;
mod prefix_sums;
mod prime_field;
mod prime_sieve;
mod rational;
mod scanner;
/// 要素を直接書き換えると祖先の集約値を更新できないので、添字での代入は許さない。
///
/// ```compile_fail,E0594
/// use competition::{Additive, SegmentTree};
/// let mut a = SegmentTree::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, SegmentTree};
/// let mut a = SegmentTree::new([1_i64], Additive::new());
/// a[0] += 2;
/// ```
mod segment_tree;
mod trial_division;
mod union_find;
mod yes_no;

pub use algebra::{Additive, Bounded, Commutative, Group, Max, Min, Zero};
pub use binary_power::{BinaryPower, binary_pow, binary_pow_mul};
pub use binary_search::{BinarySearchInteger, BinarySearchRangeExt, first_true, last_true};
pub use breadth_first_search::{
    Bfs, BfsGoal, bfs, bfs_distance, bfs_distances, bfs_to, zero_one_bfs, zero_one_bfs_distance,
    zero_one_bfs_distances, zero_one_bfs_to,
};
pub use chmin_chmax::{ChminChmax, chmax, chmin};
pub use collection::{
    AddAtExt, ChmaxAtExt, ChminAtExt, ClearExt, CollectionTypes, EntriesExt, EraseExt, FoldExt,
    HasKeyExt, InsertAtExt, InsertIfAbsentExt, IsEmptyExt, LenExt, LookupExt, PopExt, PushExt,
    RemoveAtExt, SetExt, SwapExt,
};
pub use coordinate_compression::{CoordinateCompression, CoordinateCompressionExt, compress};
pub use count_table::{CountTable, CountTableExt, count_table, count_table_dense};
pub use depth_first_search::{Dfs, dfs};
pub use dijkstra::{
    Dijkstra, DijkstraGoal, DijkstraWeight, dijkstra, dijkstra_distance, dijkstra_distances,
    dijkstra_to,
};
pub use display_line::{DisplayLine, println_display, write_line};
pub use fenwick_tree::{FenwickTree, FenwickTreeExt, fenwick_tree};
pub use graph::{Edge, Graph, IntoEdge};
pub use grid::{Dirs, Grid};
pub use index_or_minus_one::{
    IndexOrMinusOne, UnsignedToSigned, to_signed_or_minus_one, to_string_or_minus_one,
};
pub use integer::{
    Integer, IntegerExt, IntegerIteratorExt, ceil_div, floor_div, gcd, gcd_all, lcm, lcm_all,
};
pub use min_max::{max, min};
pub use monoid::{Monoid, Multiplicative, One};
pub use prefix_sums::{PrefixSums, PrefixSumsExt, prefix_sums};
pub use prime_field::{Fp, ParseFpError};
pub use prime_sieve::{BitSieve, SpfSieve, primes_up_to};
pub use rational::{LazyRational, Rational};
pub use scanner::Scanner;
pub use segment_tree::{SegmentTree, SegmentTreeExt, segment_tree};
pub use trial_division::{FactorizeExt, divisors, factorize, is_prime};
pub use union_find::UnionFind;
pub use yes_no::{YesNo, yes_no};

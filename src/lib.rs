//! 競技プログラミング用のアルゴリズムライブラリ。

mod algebra;
mod binary_power;
mod binary_search;
mod breadth_first_search;
mod chmin_chmax;
/// コレクションの操作別トレイトと、各操作に対応する自由関数。
///
/// ```
/// use competition::*;
/// collection::swap(&mut [1, 2][..], 0, 1);
/// ```
pub mod collection;
mod coordinate_compression;
/// 回数表では、最小値・最大値での更新と列の操作が使えないことを確かめる。
///
/// ```
/// use competition::*;
/// let _ = CountTable::<usize>::new();
/// fn chminatext<C: ChminAtExt + ?Sized>() {}
/// chminatext::<Vec<usize>>();
/// fn chmaxatext<C: ChmaxAtExt + ?Sized>() {}
/// chmaxatext::<Vec<usize>>();
/// fn swapext<C: SwapExt + ?Sized>() {}
/// swapext::<Vec<usize>>();
/// fn pushext<C: PushExt + ?Sized>() {}
/// pushext::<Vec<usize>>();
/// fn popext<C: PopExt + ?Sized>() {}
/// popext::<Vec<usize>>();
/// fn insertatext<C: InsertAtExt + ?Sized>() {}
/// insertatext::<Vec<usize>>();
/// fn removeatext<C: RemoveAtExt + ?Sized>() {}
/// removeatext::<Vec<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChminAtExt;
/// fn require<C: ChminAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::ChmaxAtExt;
/// fn require<C: ChmaxAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::SwapExt;
/// fn require<C: SwapExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PushExt;
/// fn require<C: PushExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::PopExt;
/// fn require<C: PopExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::InsertAtExt;
/// fn require<C: InsertAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
///
/// ```compile_fail,E0277
/// use competition::RemoveAtExt;
/// fn require<C: RemoveAtExt + ?Sized>() {}
/// require::<competition::CountTable<usize>>();
/// ```
mod count_table;
mod depth_first_search;
mod dijkstra;
mod display_line;
/// 添字での書き換え、逆元のない演算での `set`・`fold`、可換と宣言していない演算が使えないことを確かめる。
///
/// ```
/// use competition::{Additive, FenwickTree, Max, Multiplicative, SegmentTree};
/// let mut a = FenwickTree::new([1_i64], Additive::new());
/// a.set(0, a[0] + 2);
/// assert_eq!(a.fold(..), 3);
/// assert_eq!(FenwickTree::new([1_i64], Max::new()).prefix_fold(1), 1);
/// let _ = SegmentTree::new([1_i64], Multiplicative::new());
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, FenwickTree};
/// let mut a = FenwickTree::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, FenwickTree};
/// let mut a = FenwickTree::new([1_i64], Additive::new());
/// a[0] += 2;
/// ```
///
/// ```compile_fail,E0599
/// use competition::{FenwickTree, Max};
/// let mut a = FenwickTree::new([1_i64], Max::new());
/// a.set(0, 2);
/// ```
///
/// ```compile_fail,E0599
/// use competition::{FenwickTree, Max};
/// let a = FenwickTree::new([1_i64], Max::new());
/// a.fold(..);
/// ```
///
/// ```compile_fail,E0277
/// use competition::{FenwickTree, Multiplicative};
/// let a = FenwickTree::new([1_i64], Multiplicative::new());
/// ```
mod fenwick_tree;
mod graph;
/// 長方形の盤面 [`Grid`] と近傍の種類 [`Dirs`]、座標型 [`grid::Pos`]、盤面操作の自由関数。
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
/// 自由関数 `fold`・`collection::swap`・`grid::transpose` は、`use competition::*;` では入らないことを確かめる。
///
/// ```compile_fail,E0425
/// use competition::*;
/// swap(&mut [1, 2][..], 0, 1);
/// ```
///
/// ```compile_fail,E0425
/// use competition::*;
/// let board = Grid::from_vec(1, 2, vec![1, 2]);
/// let _ = transpose(&board);
/// ```
///
/// ```compile_fail,E0425
/// use competition::*;
/// let a = PrefixSums::from_unsigned([2_u64, 3, 5]);
/// fold(&a, 1..);
/// ```
///
/// 静的な列なので、添字での代入と `set` ができないことを確かめる。
///
/// ```
/// use competition::{Additive, PrefixSums, SetExt};
/// let a = PrefixSums::new([1_i64], Additive::new());
/// let mut values = a.as_slice().to_vec();
/// values[0] = 3;
/// values.set(0, 2);
/// assert_eq!(a[0], 1);
/// ```
///
/// ```compile_fail,E0594
/// use competition::{Additive, PrefixSums};
/// let mut a = PrefixSums::new([1_i64], Additive::new());
/// a[0] = 2;
/// ```
///
/// ```compile_fail,E0599
/// use competition::{Additive, PrefixSums, SetExt};
/// let mut a = PrefixSums::new([1_i64], Additive::new());
/// a.set(0, 2);
/// ```
mod prefix_sums;
/// `2^31` 未満の素数でない法では、値を作れないことを確かめる。
///
/// ```
/// type F = competition::Fp<2147483647>; // 2^31 - 1 は素数
/// let _ = (F::new(0), F::ZERO, F::ONE, F::from(0u32), F::default());
/// ```
///
/// ```compile_fail
/// let _ = competition::Fp::<1>::new(0); // 素数でない
/// ```
///
/// ```compile_fail
/// let _ = competition::Fp::<4>::ZERO; // 素数でない
/// ```
///
/// ```compile_fail
/// let _ = competition::Fp::<1000000000>::ONE; // 素数でない
/// ```
///
/// ```compile_fail
/// let _ = competition::Fp::<{ 1 << 31 }>::from(0u32); // 2^31 以上
/// ```
///
/// ```compile_fail
/// let _ = competition::Fp::<2147483659>::default(); // 2^31 以上の素数
/// ```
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

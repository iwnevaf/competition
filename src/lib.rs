//! 競技プログラミング用のアルゴリズムライブラリ。

mod algebra;
mod binary_power;
mod binary_search;
mod breadth_first_search;
mod chmin_chmax;
mod coordinate_compression;
mod count_table;
mod depth_first_search;
mod dijkstra;
mod graph;
mod integer;
mod monoid;
mod prefix_sums;
mod prime_field;
mod rational;
mod union_find;

pub use algebra::{Additive, Bounded, Commutative, Group, Max, Min, Zero};
pub use binary_power::{BinaryPower, binary_pow, binary_pow_mul};
pub use binary_search::{BinarySearchInteger, BinarySearchRangeExt, first_true, last_true};
pub use breadth_first_search::{Bfs, bfs, zero_one_bfs};
pub use chmin_chmax::{ChminChmax, chmax, chmin};
pub use coordinate_compression::{CoordinateCompression, CoordinateCompressionExt, compress};
pub use count_table::{CountTable, CountTableExt, count_table, count_table_dense};
pub use depth_first_search::{Dfs, dfs};
pub use dijkstra::{
    Dijkstra, DijkstraGoal, DijkstraWeight, dijkstra, dijkstra_distance, dijkstra_distances,
    dijkstra_to,
};
pub use graph::{Edge, Graph, IntoEdge};
pub use integer::{
    Integer, IntegerExt, IntegerIteratorExt, ceil_div, floor_div, gcd, gcd_all, lcm, lcm_all,
};
pub use monoid::{Monoid, Multiplicative, One};
pub use prefix_sums::{PrefixSumsExt, prefix_sums};
pub use prime_field::Fp;
pub use rational::{LazyRational, Rational};
pub use union_find::UnionFind;

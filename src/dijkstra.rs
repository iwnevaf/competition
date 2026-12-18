use crate::{Graph, Zero};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[cfg(test)]
mod tests;

/// Dijkstra 法の重みと距離に使う型。非負値の加算は順序を保つこと。
pub trait DijkstraWeight: Copy + Ord + Zero {
    /// 非負値同士の和を返す。型の上限を超えるときだけ `None`。
    fn checked_add(self, rhs: Self) -> Option<Self>;
}

macro_rules! impl_dijkstra_weight {
    ($($t:ty),*) => {$(
        impl DijkstraWeight for $t {
            fn checked_add(self, rhs: Self) -> Option<Self> {
                <$t>::checked_add(self, rhs)
            }
        }
    )*};
}
impl_dijkstra_weight!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// 多始点 Dijkstra 法の結果。`order` 以外の配列の長さは頂点数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dijkstra<W> {
    /// 最も近い始点からの距離。到達不能または型の上限を超えた場合は `None`。
    pub dist: Vec<Option<W>>,
    /// 最短路木の親。始点と距離のない頂点は `None`。
    pub parent: Vec<Option<usize>>,
    /// 親からの辺の入力時の添字。親がなければ `None`。
    pub parent_edge: Vec<Option<usize>>,
    /// 距離のある各頂点を確定順に並べた列。同距離の順は不定。
    pub order: Vec<usize>,
}

impl<W> Dijkstra<W> {
    /// 始点から `v` までの最短路を両端を含む頂点列で返す。始点なら `[v]`。
    /// 距離なしなら `None`、範囲外ならパニック。返す頂点数 L に対し O(1 + L)。
    pub fn path_to(&self, v: usize) -> Option<Vec<usize>> {
        self.dist[v].as_ref()?;
        Some(restore(&self.parent, v))
    }
}

/// ゴールまでの最短距離と経路復元用の情報。
#[derive(Clone, Debug)]
pub struct DijkstraGoal<W> {
    /// 最も近い始点からゴールまでの距離。
    pub dist: W,
    parent: Vec<Option<usize>>,
    target: usize,
}

impl<W> DijkstraGoal<W> {
    /// 始点からゴールまでの最短路を両端を含む頂点列で返す。頂点数 L に対し O(L)。
    pub fn path(&self) -> Vec<usize> {
        restore(&self.parent, self.target)
    }
}

fn restore(parent: &[Option<usize>], target: usize) -> Vec<usize> {
    let mut path: Vec<_> = std::iter::successors(Some(target), |&v| parent[v]).collect();
    path.reverse();
    path
}

/// 非負重みでいずれかの始点からの最短距離と最短路木を返す。同距離の経路の選択は不定。
/// 始点列は空でも重複してもよい。到達不能または型の上限超過なら距離は `None`。
/// 範囲外の始点や走査した負辺でパニック。頂点数 n、辺数 m、重複込みの始点数 k に対し
/// 時間 O(k + (n + m) log(n + m + 2))、追加領域 O(n + m)。
pub fn dijkstra<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Dijkstra<W> {
    let mut parent = vec![None; g.vertex_count()];
    let mut parent_edge = vec![None; g.vertex_count()];
    let mut order = Vec::new();
    let (dist, _) = search(
        g,
        sources,
        None,
        |v| order.push(v),
        |u, v, id| {
            parent[v] = Some(u);
            parent_edge[v] = Some(id);
        },
    );
    Dijkstra {
        dist,
        parent,
        parent_edge,
        order,
    }
}

/// 非負重みで [`dijkstra`] と同じ全頂点の距離だけを返す。未到達・上限超過は `None`。
/// 始点の範囲外・走査した負辺でパニック。計算量は [`dijkstra`] と同じ。
pub fn dijkstra_distances<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
) -> Vec<Option<W>> {
    search(g, sources, None, |_| {}, |_, _, _| {}).0
}

/// 非負重みで `t` までの距離と経路復元用の情報を返し、確定時に終了する。
/// 未到達・上限超過は `None`。始点・ゴールの範囲外、走査した負辺でパニック。
/// 最悪計算量は [`dijkstra`] と同じ。
pub fn dijkstra_to<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<DijkstraGoal<W>> {
    let mut parent = vec![None; g.vertex_count()];
    let dist = search(g, sources, Some(t), |_| {}, |u, v, _| parent[v] = Some(u)).0[t]?;
    Some(DijkstraGoal {
        dist,
        parent,
        target: t,
    })
}

/// 非負重みで `t` までの距離だけを返し、確定時に終了する。未到達・上限超過は `None`。
/// 始点・ゴールの範囲外、走査した負辺でパニック。最悪計算量は [`dijkstra`] と同じ。
pub fn dijkstra_distance<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    t: usize,
) -> Option<W> {
    search(g, sources, Some(t), |_| {}, |_, _, _| {}).0[t]
}

/// 距離配列とヒープへの追加回数を返す。ゴール指定時には他の距離は未確定の場合がある。
fn search<W: DijkstraWeight>(
    g: &Graph<W>,
    sources: impl IntoIterator<Item = usize>,
    target: Option<usize>,
    mut settle: impl FnMut(usize),
    mut relax: impl FnMut(usize, usize, usize),
) -> (Vec<Option<W>>, usize) {
    let n = g.vertex_count();
    assert!(target.is_none_or(|t| t < n), "ゴールが範囲外です");
    let mut dist = vec![None; n];
    let mut heap = BinaryHeap::new();
    for s in sources {
        if dist[s].is_none() {
            dist[s] = Some(W::zero());
            heap.push(Reverse((W::zero(), s)));
        }
    }
    let mut pushes = heap.len();
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u] != Some(d) {
            continue;
        }
        settle(u);
        if Some(u) == target {
            break;
        }
        for e in g.edges(u) {
            assert!(e.weight >= W::zero(), "辺の重みが負です");
            let Some(next) = d.checked_add(e.weight) else {
                continue;
            };
            if dist[e.to].is_none_or(|old| next < old) {
                dist[e.to] = Some(next);
                relax(u, e.to, e.id);
                heap.push(Reverse((next, e.to)));
                pushes += 1;
            }
        }
    }
    (dist, pushes)
}

impl<W: DijkstraWeight> Graph<W> {
    /// 非負重みの全点距離と最短路木。範囲外の始点・走査した負辺でパニック。詳細・計算量は [`dijkstra`]。
    pub fn dijkstra(&self, sources: impl IntoIterator<Item = usize>) -> Dijkstra<W> {
        dijkstra(self, sources)
    }

    /// 非負重みの全点距離。未到達・上限超過は `None`。前提・計算量は [`dijkstra_distances`]。
    pub fn dijkstra_distances(&self, sources: impl IntoIterator<Item = usize>) -> Vec<Option<W>> {
        dijkstra_distances(self, sources)
    }

    /// 非負重みでゴールまでの距離と経路。未到達・上限超過は `None`。前提・計算量は [`dijkstra_to`]。
    pub fn dijkstra_to(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<DijkstraGoal<W>> {
        dijkstra_to(self, sources, t)
    }

    /// 非負重みでゴールまでの距離。未到達・上限超過は `None`。前提・計算量は [`dijkstra_distance`]。
    pub fn dijkstra_distance(
        &self,
        sources: impl IntoIterator<Item = usize>,
        t: usize,
    ) -> Option<W> {
        dijkstra_distance(self, sources, t)
    }
}

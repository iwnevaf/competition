/// `0..n` の要素をグループに分け、グループの併合と、同じグループかの判定を行う。
///
/// - 作る: [`new`](UnionFind::new)
/// - 併合する: [`unite`](UnionFind::unite)
/// - 判定する: [`same`](UnionFind::same)
///
/// ```
/// use competition::UnionFind;
/// let mut uf = UnionFind::new(4);
/// uf.unite(0, 1);
/// uf.unite(1, 2);
/// assert!(uf.same(0, 2));
/// assert!(!uf.same(0, 3));
/// ```
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    /// `0..n` の `n` 個の要素が、それぞれ 1 個だけのグループをなす状態で作る。O(n)。
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    /// `a` のグループと `b` のグループを 1 つにする。すでに同じなら何も変わらない。償却 O(α(n))。
    ///
    /// `a >= n` か `b >= n` ならパニックする。
    pub fn unite(&mut self, a: usize, b: usize) {
        let mut a_root = self.root(a);
        let mut b_root = self.root(b);
        if a_root == b_root {
            return;
        }

        if self.size[a_root] < self.size[b_root] {
            std::mem::swap(&mut a_root, &mut b_root);
        }
        self.parent[b_root] = a_root;
        self.size[a_root] += self.size[b_root];
    }

    /// `a` と `b` が同じグループに属するかを返す。償却 O(α(n))。
    ///
    /// 内部の木を組み替えるので、`&mut self` を取る。`a >= n` か `b >= n` ならパニックする。
    pub fn same(&mut self, a: usize, b: usize) -> bool {
        self.root(a) == self.root(b)
    }

    fn root(&mut self, mut vertex: usize) -> usize {
        while self.parent[vertex] != vertex {
            let parent = self.parent[vertex];
            self.parent[vertex] = self.parent[parent];
            vertex = self.parent[vertex];
        }
        vertex
    }
}

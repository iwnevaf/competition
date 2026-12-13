/// `0..n` の要素を併合し、同じ集合に属するかを判定する。
///
/// メモリ使用量は `O(n)`。
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    /// `n` 個の要素をそれぞれ単独の集合として初期化する。
    ///
    /// `n = 0` なら要素を持たない。時間計算量は `O(n)`。
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    /// `a` と `b` の集合を併合する。同じ集合なら連結関係は変わらない。
    ///
    /// 時間計算量は償却 `O(α(n))`。
    ///
    /// # パニック
    ///
    /// `a` または `b` が `0..n` の範囲外ならパニックする。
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

    /// `a` と `b` が同じ集合に属するかを返す。
    ///
    /// 経路圧縮のために可変借用する。時間計算量は償却 `O(α(n))`。
    ///
    /// # パニック
    ///
    /// `a` または `b` が `0..n` の範囲外ならパニックする。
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

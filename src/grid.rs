use crate::Graph;
use std::ops::{Index, IndexMut};

/// マスの座標 `(行, 列)`。左上を `(0, 0)` とし、行は下へ、列は右へ増える。
pub type Pos = (usize, usize);

/// 隣り合うマスの種類。[`Grid::neighbors`]・[`Grid::to_graph`]・[`Grid::to_graph_by`] に渡す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirs {
    /// 上下左右の 4 マス。上・右・下・左の順。
    Four,
    /// 斜めも含む 8 マス。上・右上・右・右下・下・左下・左・左上の順。
    Eight,
}

const FOUR: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const EIGHT: [(isize, isize); 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];

/// 高さ `height`・幅 `width` の長方形の盤面。マス `(r, c)` の値を `g[(r, c)]` で読み書きする（0 始まり）。範囲外ならパニックする。
///
/// マスの番号は、左上から 1 行ずつ数えた `r * width + c`。グラフに変換したときの頂点番号になる。
///
/// - 作る: [`Grid::from_rows`]（行の列）・[`Grid::from_vec`]（1 本の列）
/// - 調べる: [`height`](Self::height)・[`width`](Self::width)・[`len`](Self::len)・[`id`](Self::id)・[`pos`](Self::pos)
/// - 列挙する: [`positions`](Self::positions)・[`rows`](Self::rows)・[`neighbors`](Self::neighbors)
/// - グラフにする: [`to_graph`](Self::to_graph)・[`to_graph_by`](Self::to_graph_by)
/// - 変形する: [`transpose`](Self::transpose)・[`rotate_cw`](Self::rotate_cw)・[`padded`](Self::padded)・[`unpadded`](Self::unpadded)
///
/// ```
/// use competition::{Dirs, Grid};
///
/// // 入力からは Grid::from_rows(sc.vec(h, Scanner::bytes)) と作る
/// let g = Grid::from_rows(["..#", "#.."].map(str::bytes));
/// assert_eq!(g[(0, 2)], b'#');
///
/// // `#` 以外を通る、左上から右下までの最短手数
/// let graph = g.to_graph(Dirs::Four, |&c| c != b'#');
/// assert_eq!(graph.bfs_distance([g.id((0, 0))], g.id((1, 2))), Some(3));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    height: usize,
    width: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    /// 高さ `height`、幅 `width` と、左上から 1 行ずつ並べた値の列 `cells` から盤面を作る。`(r, c)` の値は `cells[r * width + c]` になる。
    ///
    /// `cells` の長さが `height * width` と異なるか、この積が `usize` に収まらなければパニックする。高さか幅が 0 でもよい。`O(1)`。
    pub fn from_vec(height: usize, width: usize, cells: Vec<T>) -> Self {
        let expected = height
            .checked_mul(width)
            .expect("Grid::from_vec: 高さと幅の積が usize に収まりません");
        assert_eq!(
            cells.len(),
            expected,
            "Grid::from_vec: 要素数 {} が {height} × {width} = {expected} と一致しません",
            cells.len()
        );
        Self {
            height,
            width,
            cells,
        }
    }

    /// 行の列から盤面を作る。`(r, c)` の値は、`r` 番目の行の `c` 番目の要素になる。
    ///
    /// 幅は最初の行の長さとし、長さの異なる行があればパニックする。行がなければ `0 × 0`。
    /// マスの個数を `n` として `O(height + n)`。
    ///
    /// ```
    /// use competition::{Grid, Scanner};
    ///
    /// let mut sc = Scanner::new("ab\ncd");
    /// let g = Grid::from_rows(sc.vec(2, Scanner::bytes));
    /// assert_eq!(g[(1, 0)], b'c');
    /// ```
    pub fn from_rows<R: IntoIterator<Item = T>>(rows: impl IntoIterator<Item = R>) -> Self {
        let mut height = 0;
        let mut width = None;
        let mut cells = Vec::new();
        for row in rows {
            let before = cells.len();
            cells.extend(row);
            let row_len = cells.len() - before;
            match width {
                None => width = Some(row_len),
                Some(expected) => assert_eq!(
                    row_len, expected,
                    "Grid::from_rows: {height} 行目の長さ {row_len} が先頭行の {expected} と一致しません"
                ),
            }
            height += 1;
        }
        Self {
            height,
            width: width.unwrap_or(0),
            cells,
        }
    }

    /// 高さ（行の数）を返す。`O(1)`。
    pub fn height(&self) -> usize {
        self.height
    }

    /// 幅（列の数）を返す。`O(1)`。
    pub fn width(&self) -> usize {
        self.width
    }

    /// マスの個数 `height * width` を返す。`O(1)`。
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// マスの個数が 0 かを返す。`O(1)`。
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// マス `(r, c)` の番号 `r * width + c` を返す。グラフに変換したときの頂点番号になる。
    ///
    /// 範囲外ならパニックする。`O(1)`。
    pub fn id(&self, (r, c): Pos) -> usize {
        assert!(
            r < self.height && c < self.width,
            "Grid: 座標 ({r}, {c}) が {} × {} の範囲外です",
            self.height,
            self.width
        );
        r * self.width + c
    }

    /// 番号 `id` のマスの座標 `(r, c)` を返す。[`id`](Self::id) の逆。
    ///
    /// `id` が [`len`](Self::len) 以上ならパニックする。`O(1)`。
    pub fn pos(&self, id: usize) -> Pos {
        assert!(
            id < self.cells.len(),
            "Grid: 番号 {id} がマス数 {} の範囲外です",
            self.cells.len()
        );
        (id / self.width, id % self.width)
    }

    /// すべてのマスの座標 `(r, c)` を、番号 `r * width + c` の昇順に返すイテレータ。
    ///
    /// 盤面を借用しないので、回しながら `g[p] = x` と書き換えられる。全体で `O(n)`（`n` はマスの個数）。
    ///
    /// ```
    /// use competition::Grid;
    ///
    /// let g = Grid::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(g.positions().find(|&p| g[p] == 3), Some((1, 0)));
    /// ```
    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        positions(self)
    }

    /// 各行を、長さ `width` のスライスとして、上から順に `height` 個返すイテレータ。
    ///
    /// 全体で `O(height)`。
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> + '_ {
        rows(self)
    }

    /// マス `p` に隣り合うマスの座標のうち、盤面にあるものを返すイテレータ。
    ///
    /// `Dirs::Four` は上・右・下・左、`Dirs::Eight` は上・右上・右・右下・下・左下・左・左上の順。
    /// 盤面を借用しない。`p` が範囲外ならパニックする。全体で `O(1)`。
    ///
    /// ```
    /// use competition::{Dirs, Grid};
    ///
    /// let g = Grid::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(g.neighbors((0, 0), Dirs::Four).collect::<Vec<_>>(), [(0, 1), (1, 0)]);
    /// ```
    pub fn neighbors(&self, p: Pos, dirs: Dirs) -> impl Iterator<Item = Pos> + use<T> {
        neighbors(self, p, dirs)
    }

    /// マスを頂点とする有向グラフを返す。隣り合うマス `p`・`q` について、`edge(p, q)` が `Some(w)` のとき、`p` から `q` への重み `w` の辺を張る。
    ///
    /// マス `p` の頂点番号は `g.id(p)`、頂点数は `g.len()`。両方の向きを別々に調べる。
    /// `edge` は、`p` を番号の昇順に、`q` を `neighbors(p, dirs)` の順に見て、1 回ずつ呼ぶ。辺の添字は加えた順に付く。
    /// 時間・メモリとも `O(n)`（`edge` が `O(1)` のとき）。
    ///
    /// ```
    /// use competition::{Dirs, Grid};
    ///
    /// // 壁 `#` に入る移動の重みを 1 とする
    /// let g = Grid::from_rows([".#."].map(str::bytes));
    /// let graph = g.to_graph_by(Dirs::Four, |_, q| Some(u8::from(g[q] == b'#')));
    /// assert_eq!(graph.zero_one_bfs_distance([g.id((0, 0))], g.id((0, 2))), Some(1));
    /// ```
    pub fn to_graph_by<W>(&self, dirs: Dirs, edge: impl FnMut(Pos, Pos) -> Option<W>) -> Graph<W> {
        to_graph_by(self, dirs, edge)
    }

    /// マスを頂点とする重みなしの有向グラフを返す。隣り合うマス `p`・`q` のうち、`passable` が両方の値で `true` のものに、`p` から `q` への辺を張る。
    ///
    /// マス `p` の頂点番号は `g.id(p)`、頂点数は `g.len()`。通れないマスは、辺のない頂点になる。
    /// `passable` は、同じマスに対していつも同じ結果を返すこと。
    /// 時間・メモリとも `O(n)`（`passable` が `O(1)` のとき）。
    ///
    /// ```
    /// use competition::{Dirs, Grid};
    ///
    /// let g = Grid::from_rows(["..#", "#.."].map(str::bytes));
    /// let graph = g.to_graph(Dirs::Four, |&c| c != b'#');
    /// assert_eq!(graph.bfs_distance([g.id((0, 0))], g.id((1, 2))), Some(3));
    /// ```
    pub fn to_graph(&self, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()> {
        to_graph(self, dirs, passable)
    }

    /// 行と列を入れ替えた、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, r)` に移る。`O(n)`。
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        transpose(self)
    }

    /// 時計回りに 90 度回した、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, height - 1 - r)` に移る。`O(n)`。
    ///
    /// 180 度の回転は 2 回、反時計回りの回転は 3 回使う。
    ///
    /// ```
    /// use competition::Grid;
    ///
    /// let g = Grid::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(g.rotate_cw(), Grid::from_rows([[4, 1], [5, 2], [6, 3]]));
    /// ```
    pub fn rotate_cw(&self) -> Self
    where
        T: Clone,
    {
        rotate_cw(self)
    }

    /// 周りに厚さ 1 の枠を加えた、高さ `height + 2`・幅 `width + 2` の盤面を返す。元の `(r, c)` の値は `(r + 1, c + 1)` に移り、枠の値は `border` になる。
    ///
    /// 大きさが `usize` に収まらなければパニックする。返す盤面のマス数に比例する時間がかかる。
    pub fn padded(&self, border: T) -> Self
    where
        T: Clone,
    {
        padded(self, border)
    }

    /// 周りの 1 マスずつを除いた、高さ `height - 2`・幅 `width - 2` の盤面を返す。元の `(r, c)` の値は `(r - 1, c - 1)` に移り、外周の値は捨てる。
    ///
    /// 高さか幅が 2 未満ならパニックする。返す盤面のマス数に比例する時間がかかる。
    pub fn unpadded(&self) -> Self
    where
        T: Clone,
    {
        unpadded(self)
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    /// マス `p = (r, c)` の値への参照を返す。`g[(r, c)]` と書く。範囲外ならパニックする。`O(1)`。
    fn index(&self, p: Pos) -> &Self::Output {
        let index = self.id(p);
        &self.cells[index]
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    /// マス `p = (r, c)` の値を書き換えられる参照を返す。`g[(r, c)] = x` と書く。範囲外ならパニックする。`O(1)`。
    fn index_mut(&mut self, p: Pos) -> &mut Self::Output {
        let index = self.id(p);
        &mut self.cells[index]
    }
}

/// 盤面 `board` の自由関数版。[`Grid::positions`] と同じ結果を返す。
///
/// すべてのマスの座標 `(r, c)` を、番号 `r * width + c` の昇順に返すイテレータ。
///
/// 盤面を借用しないので、回しながら `board[p] = x` と書き換えられる。全体で `O(n)`（`n` はマスの個数）。
pub fn positions<T>(board: &Grid<T>) -> impl Iterator<Item = Pos> + use<T> {
    let (len, width) = (board.cells.len(), board.width);
    (0..len).map(move |i| (i / width, i % width))
}

/// 盤面 `board` の自由関数版。[`Grid::rows`] と同じ結果を返す。
///
/// 各行を、長さ `width` のスライスとして、上から順に `height` 個返すイテレータ。
///
/// 全体で `O(height)`。
pub fn rows<T>(board: &Grid<T>) -> impl ExactSizeIterator<Item = &[T]> + '_ {
    let width = board.width;
    (0..board.height).map(move |r| &board.cells[r * width..(r + 1) * width])
}

/// 盤面 `board` の自由関数版。[`Grid::neighbors`] と同じ結果を返す。
///
/// マス `p` に隣り合うマスの座標のうち、盤面にあるものを返すイテレータ。
///
/// `Dirs::Four` は上・右・下・左、`Dirs::Eight` は上・右上・右・右下・下・左下・左・左上の順。
/// 盤面を借用しない。`p` が範囲外ならパニックする。全体で `O(1)`。
pub fn neighbors<T>(board: &Grid<T>, p: Pos, dirs: Dirs) -> impl Iterator<Item = Pos> + use<T> {
    let _ = board.id(p);
    let (height, width) = (board.height, board.width);
    let (r, c) = p;
    let deltas: &'static [(isize, isize)] = match dirs {
        Dirs::Four => &FOUR,
        Dirs::Eight => &EIGHT,
    };
    deltas.iter().filter_map(move |&(dr, dc)| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        (nr < height && nc < width).then_some((nr, nc))
    })
}

/// 盤面 `board` の自由関数版。[`Grid::to_graph_by`] と同じ結果を返す。
///
/// マスを頂点とする有向グラフを返す。隣り合うマス `p`・`q` について、`edge(p, q)` が `Some(w)` のとき、`p` から `q` への重み `w` の辺を張る。
///
/// マス `p` の頂点番号は `board.id(p)`、頂点数は `board.len()`。両方の向きを別々に調べる。
/// `edge` は、`p` を番号の昇順に、`q` を `neighbors(p, dirs)` の順に見て、1 回ずつ呼ぶ。辺の添字は加えた順に付く。
/// 時間・メモリとも `O(n)`（`edge` が `O(1)` のとき）。
pub fn to_graph_by<T, W>(
    board: &Grid<T>,
    dirs: Dirs,
    mut edge: impl FnMut(Pos, Pos) -> Option<W>,
) -> Graph<W> {
    let (height, width) = (board.height, board.width);
    let deltas: &'static [(isize, isize)] = match dirs {
        Dirs::Four => &FOUR,
        Dirs::Eight => &EIGHT,
    };
    let (mut r, mut c, mut u, mut k) = (0usize, 0usize, 0usize, 0usize);
    let edges = std::iter::from_fn(move || {
        while r < height && width > 0 {
            while k < deltas.len() {
                let (dr, dc) = deltas[k];
                k += 1;
                let Some(nr) = r.checked_add_signed(dr) else {
                    continue;
                };
                let Some(nc) = c.checked_add_signed(dc) else {
                    continue;
                };
                if nr >= height || nc >= width {
                    continue;
                }
                if let Some(w) = edge((r, c), (nr, nc)) {
                    return Some((u, nr * width + nc, w));
                }
            }
            k = 0;
            u += 1;
            c += 1;
            if c == width {
                c = 0;
                r += 1;
            }
        }
        None
    });
    Graph::directed(board.len(), edges)
}

/// 盤面 `board` の自由関数版。[`Grid::to_graph`] と同じ結果を返す。
///
/// マスを頂点とする重みなしの有向グラフを返す。隣り合うマス `p`・`q` のうち、`passable` が両方の値で `true` のものに、`p` から `q` への辺を張る。
///
/// マス `p` の頂点番号は `board.id(p)`、頂点数は `board.len()`。通れないマスは、辺のない頂点になる。
/// `passable` は、同じマスに対していつも同じ結果を返すこと。
/// 時間・メモリとも `O(n)`（`passable` が `O(1)` のとき）。
pub fn to_graph<T>(board: &Grid<T>, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()> {
    to_graph_by(board, dirs, |p, q| {
        (passable(&board[p]) && passable(&board[q])).then_some(())
    })
}

/// 盤面 `board` の自由関数版。[`Grid::transpose`] と同じ結果を返す。
///
/// 行と列を入れ替えた、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, r)` に移る。`O(n)`。
pub fn transpose<T: Clone>(board: &Grid<T>) -> Grid<T> {
    let (height, width) = (board.width, board.height);
    let cells = (0..board.cells.len())
        .map(|i| board[(i % width, i / width)].clone())
        .collect();
    Grid::from_vec(height, width, cells)
}

/// 盤面 `board` の自由関数版。[`Grid::rotate_cw`] と同じ結果を返す。
///
/// 時計回りに 90 度回した、高さ `width`・幅 `height` の盤面を返す。元の `(r, c)` の値は `(c, height - 1 - r)` に移る。`O(n)`。
///
/// 180 度の回転は 2 回、反時計回りの回転は 3 回使う。
pub fn rotate_cw<T: Clone>(board: &Grid<T>) -> Grid<T> {
    let (height, width) = (board.width, board.height);
    let cells = (0..board.cells.len())
        .map(|i| board[(width - 1 - i % width, i / width)].clone())
        .collect();
    Grid::from_vec(height, width, cells)
}

/// 盤面 `board` の自由関数版。[`Grid::padded`] と同じ結果を返す。
///
/// 周りに厚さ 1 の枠を加えた、高さ `height + 2`・幅 `width + 2` の盤面を返す。元の `(r, c)` の値は `(r + 1, c + 1)` に移り、枠の値は `border` になる。
///
/// 大きさが `usize` に収まらなければパニックする。返す盤面のマス数に比例する時間がかかる。
pub fn padded<T: Clone>(board: &Grid<T>, border: T) -> Grid<T> {
    let height = board
        .height
        .checked_add(2)
        .expect("Grid::padded: 出力の高さが usize に収まりません");
    let width = board
        .width
        .checked_add(2)
        .expect("Grid::padded: 出力の幅が usize に収まりません");
    let len = height
        .checked_mul(width)
        .expect("Grid::padded: 出力のマス数が usize に収まりません");
    let cells = (0..len)
        .map(|i| {
            let (r, c) = (i / width, i % width);
            if r == 0 || r + 1 == height || c == 0 || c + 1 == width {
                border.clone()
            } else {
                board[(r - 1, c - 1)].clone()
            }
        })
        .collect();
    Grid::from_vec(height, width, cells)
}

/// 盤面 `board` の自由関数版。[`Grid::unpadded`] と同じ結果を返す。
///
/// 周りの 1 マスずつを除いた、高さ `height - 2`・幅 `width - 2` の盤面を返す。元の `(r, c)` の値は `(r - 1, c - 1)` に移り、外周の値は捨てる。
///
/// 高さか幅が 2 未満ならパニックする。返す盤面のマス数に比例する時間がかかる。
pub fn unpadded<T: Clone>(board: &Grid<T>) -> Grid<T> {
    let height = board
        .height
        .checked_sub(2)
        .expect("Grid::unpadded: 高さが 2 未満です");
    let width = board
        .width
        .checked_sub(2)
        .expect("Grid::unpadded: 幅が 2 未満です");
    let cells = (0..height * width)
        .map(|i| board[(i / width + 1, i % width + 1)].clone())
        .collect();
    Grid::from_vec(height, width, cells)
}

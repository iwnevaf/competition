use crate::Graph;
use std::ops::{Index, IndexMut};

/// マスの座標 `(行, 列)`。0 始まり。
pub type Pos = (usize, usize);

/// 近傍の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirs {
    /// 上・右・下・左。
    Four,
    /// 上・右上・右・右下・下・左下・左・左上。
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

/// 高さ `height`・幅 `width` の長方形の盤面。要素を行優先の 1 本の列で持つ。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    height: usize,
    width: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    /// 行優先の要素列 `cells` から高さ `height`・幅 `width` の盤面を作る。
    ///
    /// `height * width` が `usize` に収まらないか、`cells.len()` と一致しなければパニックする。
    /// `0 × w` や `h × 0` でも与えた高さ・幅を保つ。時間計算量は `O(1)`。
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

    /// 各行を左から並べた列から盤面を作る。
    ///
    /// 行が 1 つもなければ `0 × 0`、要素数 0 の行が `h` 個なら `h × 0`。
    /// 要素数が最初の行と異なる行があればパニックする。
    /// 要素数 `n`、行数 `height` に対して時間計算量は `O(n + height)`。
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

    /// 盤面の高さ（行数）を返す。時間計算量は `O(1)`。
    pub fn height(&self) -> usize {
        self.height
    }

    /// 盤面の幅（列数）を返す。時間計算量は `O(1)`。
    pub fn width(&self) -> usize {
        self.width
    }

    /// 盤面のマス数 `height * width` を返す。時間計算量は `O(1)`。
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// マス数が 0 かどうかを返す。時間計算量は `O(1)`。
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 座標 `p = (r, c)` を行優先の頂点番号 `r * width + c` に変換する。
    ///
    /// `r >= height` または `c >= width` ならパニックする。時間計算量は `O(1)`。
    pub fn id(&self, (r, c): Pos) -> usize {
        assert!(
            r < self.height && c < self.width,
            "Grid: 座標 ({r}, {c}) が {} × {} の範囲外です",
            self.height,
            self.width
        );
        r * self.width + c
    }

    /// 行優先の頂点番号 `id` を座標 `(r, c)` に変換する。
    ///
    /// `id >= len()` ならパニックする。時間計算量は `O(1)`。
    pub fn pos(&self, id: usize) -> Pos {
        assert!(
            id < self.cells.len(),
            "Grid: 番号 {id} がマス数 {} の範囲外です",
            self.cells.len()
        );
        (id / self.width, id % self.width)
    }

    /// [`positions`] と同じ。全マスを行優先（`id` の昇順）に返す。盤面を借用しない。
    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        positions(self)
    }

    /// [`rows`] と同じ。各行を長さ `width` のスライスとして上から `height` 個返す。
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> + '_ {
        rows(self)
    }

    /// [`neighbors`] と同じ。`p` の盤内の近傍を `dirs` の順で返す。盤面を借用しない。
    pub fn neighbors(&self, p: Pos, dirs: Dirs) -> impl Iterator<Item = Pos> + use<T> {
        neighbors(self, p, dirs)
    }

    /// [`to_graph_by`] と同じ。隣接マス間の辺を `edge` で決めて有向グラフに変換する。
    pub fn to_graph_by<W>(&self, dirs: Dirs, edge: impl FnMut(Pos, Pos) -> Option<W>) -> Graph<W> {
        to_graph_by(self, dirs, edge)
    }

    /// [`to_graph`] と同じ。両端が通行可能な隣接にだけ重みなしの有向辺を張る。
    pub fn to_graph(&self, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()> {
        to_graph(self, dirs, passable)
    }

    /// [`transpose`] と同じ。行と列を入れ替えた `width × height` の盤面を返す。
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        transpose(self)
    }

    /// [`rotate_cw`] と同じ。時計回りに 90 度回した `width × height` の盤面を返す。
    pub fn rotate_cw(&self) -> Self
    where
        T: Clone,
    {
        rotate_cw(self)
    }

    /// [`padded`] と同じ。全周に厚さ 1 の枠 `border` を加えた盤面を返す。
    pub fn padded(&self, border: T) -> Self
    where
        T: Clone,
    {
        padded(self, border)
    }

    /// [`unpadded`] と同じ。全周を 1 マスずつ除いた盤面を返す。
    pub fn unpadded(&self) -> Self
    where
        T: Clone,
    {
        unpadded(self)
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    fn index(&self, p: Pos) -> &Self::Output {
        let index = self.id(p);
        &self.cells[index]
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, p: Pos) -> &mut Self::Output {
        let index = self.id(p);
        &mut self.cells[index]
    }
}

/// 全マスを行優先（`id` の昇順）に `len()` 個返す。盤面を借用しない。
///
/// 最後まで回す時間計算量はマス数 `n` に対して `O(n)`。
pub fn positions<T>(board: &Grid<T>) -> impl Iterator<Item = Pos> + use<T> {
    let (len, width) = (board.cells.len(), board.width);
    (0..len).map(move |i| (i / width, i % width))
}

/// 各行を長さ `width` のスライスとして上から `height` 個返す。
///
/// `h × 0` では空のスライスを `h` 個返す。最後まで回す時間計算量は `O(height)`。
pub fn rows<T>(board: &Grid<T>) -> impl ExactSizeIterator<Item = &[T]> + '_ {
    let width = board.width;
    (0..board.height).map(move |r| &board.cells[r * width..(r + 1) * width])
}

/// `p` の近傍のうち盤内にあるマスを返す。盤面を借用しない。
///
/// `Dirs::Four` は上・右・下・左、`Dirs::Eight` は上から時計回りの順。
/// `p` が範囲外ならパニックする。最後まで回す時間計算量は `O(1)`。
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

/// 盤面を頂点数 `len()` の有向グラフに変換する。マス `p` の頂点番号は `id(p)`。
///
/// `positions` の順に `p` を、各 `p` について `neighbors(p, dirs)` の順に `q` を見て、
/// `edge(p, q)` をこの順にちょうど 1 回ずつ呼ぶ。`Some(w)` なら重み `w` の辺を加え、
/// 辺の添字（`Edge::id`）を加えた順に 0 から振る。
/// `edge` が `O(1)` なら時間計算量は `O(n)`、追加のメモリは辺数 `m` に対して `O(n + m)`。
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

/// 両端が通行可能な隣接にだけ重みなしの有向辺を張る。通行できないマスは孤立頂点になる。
///
/// `passable` は同じマスに対して常に同じ結果を返すことを前提とする。
/// `passable` が `O(1)` なら時間計算量は `O(n)`、追加のメモリは辺数 `m` に対して `O(n + m)`。
pub fn to_graph<T>(board: &Grid<T>, dirs: Dirs, passable: impl Fn(&T) -> bool) -> Graph<()> {
    to_graph_by(board, dirs, |p, q| {
        (passable(&board[p]) && passable(&board[q])).then_some(())
    })
}

/// 行と列を入れ替えた `width × height` の盤面を返す。元の `(r, c)` を `(c, r)` に置く。
///
/// 要素の複製を `O(1)` として時間計算量は `O(n)`、追加のメモリは `n` 要素。
pub fn transpose<T: Clone>(board: &Grid<T>) -> Grid<T> {
    let (height, width) = (board.width, board.height);
    let cells = (0..board.cells.len())
        .map(|i| board[(i % width, i / width)].clone())
        .collect();
    Grid::from_vec(height, width, cells)
}

/// 時計回りに 90 度回した `width × height` の盤面を返す。元の `(r, c)` を `(c, height - 1 - r)` に置く。
///
/// 要素の複製を `O(1)` として時間計算量は `O(n)`、追加のメモリは `n` 要素。
pub fn rotate_cw<T: Clone>(board: &Grid<T>) -> Grid<T> {
    let (height, width) = (board.width, board.height);
    let cells = (0..board.cells.len())
        .map(|i| board[(width - 1 - i % width, i / width)].clone())
        .collect();
    Grid::from_vec(height, width, cells)
}

/// 全周に厚さ 1 の枠 `border` を加えた `(height + 2) × (width + 2)` の盤面を返す。
///
/// 元の `(r, c)` を `(r + 1, c + 1)` に置き、枠は `border` の複製で埋める。
/// 出力の高さ・幅・面積が `usize` に収まらなければパニックする。
/// 出力の要素数 `n'` に対して時間計算量は `O(n' + 1)`、追加のメモリは `n'` 要素。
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

/// 値を検査せずに全周を 1 マスずつ除いた `(height - 2) × (width - 2)` の盤面を返す。
///
/// 高さか幅が 2 未満ならパニックする。
/// 出力の要素数 `n'` に対して時間計算量は `O(n' + 1)`、追加のメモリは `n'` 要素。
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

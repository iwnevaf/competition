use competition::{Dirs, Edge, Grid, grid};
use std::collections::VecDeque;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn next(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
}

fn reference_neighbors(
    height: usize,
    width: usize,
    (r, c): grid::Pos,
    dirs: Dirs,
) -> Vec<grid::Pos> {
    let deltas: &[(isize, isize)] = match dirs {
        Dirs::Four => &[(-1, 0), (0, 1), (1, 0), (0, -1)],
        Dirs::Eight => &[
            (-1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
            (1, 0),
            (1, -1),
            (0, -1),
            (-1, -1),
        ],
    };
    let mut out = Vec::new();
    for &(dr, dc) in deltas {
        let nr = r as isize + dr;
        let nc = c as isize + dc;
        if 0 <= nr && nr < height as isize && 0 <= nc && nc < width as isize {
            out.push((nr as usize, nc as usize));
        }
    }
    out
}

fn reference_bfs(board: &Grid<u8>, dirs: Dirs, start: grid::Pos) -> Vec<Option<usize>> {
    let (h, w) = (board.height(), board.width());
    let mut dist = vec![None; h * w];
    let s = board.id(start);
    dist[s] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        let d = dist[board.id(p)].unwrap();
        if board[p] != b'.' {
            continue;
        }
        for q in reference_neighbors(h, w, p, dirs) {
            let v = board.id(q);
            if board[q] == b'.' && dist[v].is_none() {
                dist[v] = Some(d + 1);
                queue.push_back(q);
            }
        }
    }
    dist
}

fn assert_graphs_equal<W: PartialEq + std::fmt::Debug>(
    a: &competition::Graph<W>,
    b: &competition::Graph<W>,
) {
    assert_eq!(a.vertex_count(), b.vertex_count());
    assert_eq!(a.edge_count(), b.edge_count());
    for u in 0..a.vertex_count() {
        assert_eq!(a.edges(u), b.edges(u), "頂点 {u}");
    }
}

#[test]
fn construction_and_dimensions() {
    let g00: Grid<i32> = Grid::from_vec(0, 0, vec![]);
    let g03: Grid<i32> = Grid::from_vec(0, 3, vec![]);
    let g30: Grid<i32> = Grid::from_vec(3, 0, vec![]);
    let g23 = Grid::from_vec(2, 3, vec![1, 2, 3, 4, 5, 6]);

    assert_eq!(
        (g00.height(), g00.width(), g00.len(), g00.is_empty()),
        (0, 0, 0, true)
    );
    assert_eq!(
        (g03.height(), g03.width(), g03.len(), g03.is_empty()),
        (0, 3, 0, true)
    );
    assert_eq!(
        (g30.height(), g30.width(), g30.len(), g30.is_empty()),
        (3, 0, 0, true)
    );
    assert_eq!(
        (g23.height(), g23.width(), g23.len(), g23.is_empty()),
        (2, 3, 6, false)
    );
    assert_ne!(g03, g30);

    // 要素数不一致と面積オーバーフロー
    assert!(catch_unwind(|| Grid::from_vec(2, 3, vec![1, 2, 3, 4, 5])).is_err());
    assert!(catch_unwind(|| Grid::from_vec(2, 3, vec![1, 2, 3, 4, 5, 6, 7])).is_err());
    assert!(catch_unwind(|| Grid::from_vec(0, 3, vec![1])).is_err());
    assert!(catch_unwind(|| Grid::<i32>::from_vec(usize::MAX, 2, vec![])).is_err());

    // from_rows
    let empty: Grid<i32> = Grid::from_rows(Vec::<Vec<i32>>::new());
    assert_eq!(
        (empty.height(), empty.width(), empty.len(), empty.is_empty()),
        (0, 0, 0, true)
    );
    let three_empty: Grid<i32> = Grid::from_rows([vec![], vec![], vec![]]);
    assert_eq!(
        (
            three_empty.height(),
            three_empty.width(),
            three_empty.len(),
            three_empty.is_empty()
        ),
        (3, 0, 0, true)
    );
    let from_rows = Grid::from_rows([[1, 2, 3], [4, 5, 6]]);
    assert_eq!(from_rows, g23);

    // 行の長さ不一致
    assert!(catch_unwind(|| Grid::from_rows([vec![1, 2, 3], vec![4, 5]])).is_err());
    assert!(catch_unwind(|| Grid::from_rows([vec![1, 2], vec![3, 4, 5]])).is_err());
}

#[test]
fn rows_and_positions() {
    let mut g23 = Grid::from_vec(2, 3, vec![1, 2, 3, 4, 5, 6]);
    let rows: Vec<_> = g23.rows().collect();
    assert_eq!(rows, vec![&[1, 2, 3][..], &[4, 5, 6][..]]);
    assert_eq!(g23.rows().len(), 2);

    let g30: Grid<i32> = Grid::from_vec(3, 0, vec![]);
    let rows30: Vec<_> = g30.rows().collect();
    assert_eq!(rows30, vec![&[][..], &[][..], &[][..]]);
    assert_eq!(g30.rows().len(), 3);

    let g03: Grid<i32> = Grid::from_vec(0, 3, vec![]);
    assert_eq!(g03.rows().len(), 0);
    assert!(g03.rows().next().is_none());

    let positions: Vec<_> = g23.positions().collect();
    assert_eq!(
        positions,
        vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
    );
    assert!(g03.positions().next().is_none());
    assert!(g30.positions().next().is_none());

    // positions() のループ内で盤面を書き換えられること
    for p in g23.positions() {
        g23[p] *= 10;
    }
    assert_eq!(g23, Grid::from_vec(2, 3, vec![10, 20, 30, 40, 50, 60]));
}

#[test]
fn id_pos_and_indexing() {
    let mut g = Grid::from_vec(2, 3, vec![10, 20, 30, 40, 50, 60]);
    for id in 0..g.len() {
        let p = g.pos(id);
        assert_eq!(g.id(p), id);
        assert_eq!(g[p], (id as i32 + 1) * 10);
    }
    g[(1, 2)] = 99;
    assert_eq!(g[(1, 2)], 99);

    // 範囲外: r = height, c = width (特に高さ 2 以上の (0, width)), id = n
    assert!(catch_unwind(|| g.id((2, 0))).is_err());
    assert!(catch_unwind(|| g.id((0, 3))).is_err());
    assert!(catch_unwind(|| g.pos(6)).is_err());
    assert!(catch_unwind(|| g[(2, 0)]).is_err());
    assert!(catch_unwind(|| g[(0, 3)]).is_err());
    assert!(
        catch_unwind(|| {
            let mut h = g.clone();
            h[(2, 0)] = 0;
        })
        .is_err()
    );
    assert!(
        catch_unwind(|| {
            let mut h = g.clone();
            h[(0, 3)] = 0;
        })
        .is_err()
    );

    // 3 × 0 の pos(0) は 0 除算ではなく範囲外としてパニックする
    let g30: Grid<i32> = Grid::from_vec(3, 0, vec![]);
    let err = catch_unwind(|| g30.pos(0)).unwrap_err();
    let msg = err
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied())
        .unwrap_or("");
    assert!(msg.contains("範囲外"), "unexpected panic message: {msg}");
    assert!(catch_unwind(|| g30.id((0, 0))).is_err());

    let g03: Grid<i32> = Grid::from_vec(0, 3, vec![]);
    assert!(catch_unwind(|| g03.id((0, 0))).is_err());
    assert!(catch_unwind(|| g03.pos(0)).is_err());
}

#[test]
fn neighbors_fixed_cases() {
    let mut g33 = Grid::from_vec(3, 3, vec![0; 9]);

    // 3 × 3 の四隅・各辺の中央・中央
    let four_cases = [
        ((0, 0), vec![(0, 1), (1, 0)]),
        ((0, 1), vec![(0, 2), (1, 1), (0, 0)]),
        ((0, 2), vec![(1, 2), (0, 1)]),
        ((1, 0), vec![(0, 0), (1, 1), (2, 0)]),
        ((1, 1), vec![(0, 1), (1, 2), (2, 1), (1, 0)]),
        ((1, 2), vec![(0, 2), (2, 2), (1, 1)]),
        ((2, 0), vec![(1, 0), (2, 1)]),
        ((2, 1), vec![(1, 1), (2, 2), (2, 0)]),
        ((2, 2), vec![(1, 2), (2, 1)]),
    ];
    for (p, expected) in four_cases {
        assert_eq!(
            g33.neighbors(p, Dirs::Four).collect::<Vec<_>>(),
            expected,
            "p={p:?}"
        );
    }

    let eight_cases = [
        ((0, 0), vec![(0, 1), (1, 1), (1, 0)]),
        ((0, 1), vec![(0, 2), (1, 2), (1, 1), (1, 0), (0, 0)]),
        ((0, 2), vec![(1, 2), (1, 1), (0, 1)]),
        ((1, 0), vec![(0, 0), (0, 1), (1, 1), (2, 1), (2, 0)]),
        (
            (1, 1),
            vec![
                (0, 1),
                (0, 2),
                (1, 2),
                (2, 2),
                (2, 1),
                (2, 0),
                (1, 0),
                (0, 0),
            ],
        ),
        ((1, 2), vec![(0, 2), (2, 2), (2, 1), (1, 1), (0, 1)]),
        ((2, 0), vec![(1, 0), (1, 1), (2, 1)]),
        ((2, 1), vec![(1, 1), (1, 2), (2, 2), (2, 0), (1, 0)]),
        ((2, 2), vec![(1, 2), (2, 1), (1, 1)]),
    ];
    for (p, expected) in eight_cases {
        assert_eq!(
            g33.neighbors(p, Dirs::Eight).collect::<Vec<_>>(),
            expected,
            "p={p:?}"
        );
    }

    // 1 × 1、一行、一列
    let g11 = Grid::from_vec(1, 1, vec![0]);
    assert!(g11.neighbors((0, 0), Dirs::Four).next().is_none());
    assert!(g11.neighbors((0, 0), Dirs::Eight).next().is_none());

    let g13 = Grid::from_vec(1, 3, vec![0; 3]);
    assert_eq!(
        g13.neighbors((0, 1), Dirs::Four).collect::<Vec<_>>(),
        vec![(0, 2), (0, 0)]
    );
    assert_eq!(
        g13.neighbors((0, 1), Dirs::Eight).collect::<Vec<_>>(),
        vec![(0, 2), (0, 0)]
    );

    let g31 = Grid::from_vec(3, 1, vec![0; 3]);
    assert_eq!(
        g31.neighbors((1, 0), Dirs::Four).collect::<Vec<_>>(),
        vec![(0, 0), (2, 0)]
    );
    assert_eq!(
        g31.neighbors((1, 0), Dirs::Eight).collect::<Vec<_>>(),
        vec![(0, 0), (2, 0)]
    );

    // 範囲外はパニック（高さ 2 以上の (0, width) を含む）
    assert!(catch_unwind(|| g33.neighbors((3, 0), Dirs::Four)).is_err());
    assert!(catch_unwind(|| g33.neighbors((0, 3), Dirs::Four)).is_err());
    assert!(catch_unwind(|| g33.neighbors((0, 3), Dirs::Eight)).is_err());

    // neighbors() のループ内で盤面を書き換えられること
    for q in g33.neighbors((1, 1), Dirs::Four) {
        g33[q] += 1;
    }
    assert_eq!(g33, Grid::from_vec(3, 3, vec![0, 1, 0, 1, 0, 1, 0, 1, 0]));
}

#[test]
fn to_graph_by_and_to_graph_fixed_cases() {
    let board = Grid::from_rows([[1_i32, 2, 3], [4, 5, 6]]);

    for dirs in [Dirs::Four, Dirs::Eight] {
        let mut called = Vec::new();
        let mut expected_calls = Vec::new();
        for p in board.positions() {
            for q in board.neighbors(p, dirs) {
                expected_calls.push((p, q));
            }
        }
        let g = board.to_graph_by(dirs, |p, q| {
            called.push((p, q));
            let diff = board[q] - board[p];
            (diff.abs() != 3).then_some(diff)
        });
        assert_eq!(called, expected_calls);
        assert_eq!(g.vertex_count(), 6);

        // None を返した辺は省かれ、残った辺に 0 から添字が振られ、向きごとに異なる重みが付く
        let mut expected_id = 0;
        for p in board.positions() {
            let u = board.id(p);
            let mut expected_edges = Vec::new();
            for q in board.neighbors(p, dirs) {
                let diff = board[q] - board[p];
                if diff.abs() != 3 {
                    expected_edges.push(Edge {
                        to: board.id(q),
                        weight: diff,
                        id: expected_id,
                    });
                    expected_id += 1;
                }
            }
            assert_eq!(g.edges(u), expected_edges);
        }
        assert!(expected_id < called.len());
        assert_eq!(g.edge_count(), expected_id);
        // (0,0)->(0,1) は +1、(0,1)->(0,0) は -1
        assert_eq!(g.edges(board.id((0, 0)))[0].weight, 1);
        assert!(
            g.edges(board.id((0, 1)))
                .iter()
                .any(|e| e.to == board.id((0, 0)) && e.weight == -1)
        );
    }

    // 空盤面の頂点数は 0
    let g03: Grid<u8> = Grid::from_vec(0, 3, vec![]);
    let g30: Grid<u8> = Grid::from_vec(3, 0, vec![]);
    assert_eq!(
        g03.to_graph_by(Dirs::Four, |_, _| Some(())).vertex_count(),
        0
    );
    assert_eq!(g30.to_graph(Dirs::Eight, |_| true).vertex_count(), 0);

    // 壁は孤立頂点になり、8 方向では縦横が壁でも斜めに辺を張る
    let diag = Grid::from_rows([b".#".to_vec(), b"#.".to_vec()]);
    let g4 = diag.to_graph(Dirs::Four, |&c| c == b'.');
    for u in 0..4 {
        assert!(g4.edges(u).is_empty());
    }
    let g8 = diag.to_graph(Dirs::Eight, |&c| c == b'.');
    assert_eq!(
        g8.edges(diag.id((0, 0))),
        &[Edge {
            to: diag.id((1, 1)),
            weight: (),
            id: 0
        }]
    );
    assert!(g8.edges(diag.id((0, 1))).is_empty());
    assert!(g8.edges(diag.id((1, 0))).is_empty());
    assert_eq!(
        g8.edges(diag.id((1, 1))),
        &[Edge {
            to: diag.id((0, 0)),
            weight: (),
            id: 1
        }]
    );
    // 壁に入る辺もない
    for u in 0..4 {
        for e in g8.edges(u) {
            assert_eq!(diag[diag.pos(e.to)], b'.');
        }
    }

    // 同じ閉包を書いた to_graph_by と一致する
    let g8_by = diag.to_graph_by(Dirs::Eight, |p, q| {
        (diag[p] == b'.' && diag[q] == b'.').then_some(())
    });
    assert_graphs_equal(&g8, &g8_by);

    // 始点と終点が同じなら通行可能でも壁でも距離 0
    assert_eq!(g8.bfs_distance([diag.id((0, 0))], diag.id((0, 0))), Some(0));
    assert_eq!(g8.bfs_distance([diag.id((0, 1))], diag.id((0, 1))), Some(0));
}

#[test]
fn transpose_and_rotate_cw_fixed_cases() {
    let g23 = Grid::from_rows([[1, 2, 3], [4, 5, 6]]);
    assert_eq!(g23.transpose(), Grid::from_rows([[1, 4], [2, 5], [3, 6]]));
    assert_eq!(g23.rotate_cw(), Grid::from_rows([[4, 1], [5, 2], [6, 3]]));

    // 0 × 3 <-> 3 × 0、1 × 1
    let g03: Grid<i32> = Grid::from_vec(0, 3, vec![]);
    let g30: Grid<i32> = Grid::from_vec(3, 0, vec![]);
    assert_eq!(g03.transpose(), g30);
    assert_eq!(g30.transpose(), g03);
    assert_eq!(g03.rotate_cw(), g30);
    assert_eq!(g30.rotate_cw(), g03);

    let g11 = Grid::from_vec(1, 1, vec![42]);
    assert_eq!(g11.transpose(), g11);
    assert_eq!(g11.rotate_cw(), g11);

    // 転置 2 回と右回転 4 回で元に戻る
    assert_eq!(g23.transpose().transpose(), g23);
    assert_eq!(g23.rotate_cw().rotate_cw().rotate_cw().rotate_cw(), g23);

    // 右回転 2 回は要素列の反転に等しい
    assert_eq!(
        g23.rotate_cw().rotate_cw(),
        Grid::from_vec(2, 3, vec![6, 5, 4, 3, 2, 1])
    );
}

#[test]
fn padded_and_unpadded_fixed_cases() {
    let g00: Grid<u8> = Grid::from_vec(0, 0, vec![]);
    let p00 = g00.padded(b'#');
    assert_eq!(p00, Grid::from_vec(2, 2, vec![b'#'; 4]));
    assert_eq!(p00.unpadded(), g00);

    let g03: Grid<u8> = Grid::from_vec(0, 3, vec![]);
    let p03 = g03.padded(b'#');
    assert_eq!(p03, Grid::from_vec(2, 5, vec![b'#'; 10]));
    assert_eq!(p03.unpadded(), g03);

    let g30: Grid<u8> = Grid::from_vec(3, 0, vec![]);
    let p30 = g30.padded(b'#');
    assert_eq!(p30, Grid::from_vec(5, 2, vec![b'#'; 10]));
    assert_eq!(p30.unpadded(), g30);

    let g23 = Grid::from_rows([[1, 2, 3], [4, 5, 6]]);
    let p23 = g23.padded(0);
    assert_eq!(
        p23,
        Grid::from_rows([
            [0, 0, 0, 0, 0],
            [0, 1, 2, 3, 0],
            [0, 4, 5, 6, 0],
            [0, 0, 0, 0, 0],
        ])
    );
    assert_eq!(p23.unpadded(), g23);

    // 高さか幅が 2 未満なら unpadded はパニック
    for (h, w) in [(0, 0), (1, 1), (1, 3), (3, 1), (0, 3), (3, 0)] {
        let g = Grid::from_vec(h, w, vec![0; h * w]);
        assert!(catch_unwind(|| g.unpadded()).is_err(), "({h}, {w})");
    }

    // padded の高さ・幅・面積オーバーフロー
    let max_h: Grid<u8> = Grid::from_vec(usize::MAX, 0, vec![]);
    assert!(catch_unwind(|| max_h.padded(0)).is_err());
    let overflow_area_h: Grid<u8> = Grid::from_vec(usize::MAX - 2, 0, vec![]);
    assert!(catch_unwind(|| overflow_area_h.padded(0)).is_err());
    let max_w: Grid<u8> = Grid::from_vec(0, usize::MAX, vec![]);
    assert!(catch_unwind(|| max_w.padded(0)).is_err());
    let overflow_area_w: Grid<u8> = Grid::from_vec(0, usize::MAX - 2, vec![]);
    assert!(catch_unwind(|| overflow_area_w.padded(0)).is_err());
}

#[test]
fn free_functions_match_methods() {
    let board = Grid::from_rows([b".#.".to_vec(), b"..#".to_vec()]);
    assert_eq!(
        grid::positions(&board).collect::<Vec<_>>(),
        board.positions().collect::<Vec<_>>()
    );
    assert_eq!(
        grid::rows(&board).collect::<Vec<_>>(),
        board.rows().collect::<Vec<_>>()
    );
    assert_eq!(
        grid::neighbors(&board, (0, 1), Dirs::Eight).collect::<Vec<_>>(),
        board.neighbors((0, 1), Dirs::Eight).collect::<Vec<_>>()
    );
    assert_graphs_equal(
        &grid::to_graph_by(&board, Dirs::Four, |p, q| Some((board[p], board[q]))),
        &board.to_graph_by(Dirs::Four, |p, q| Some((board[p], board[q]))),
    );
    assert_graphs_equal(
        &grid::to_graph(&board, Dirs::Eight, |&c| c == b'.'),
        &board.to_graph(Dirs::Eight, |&c| c == b'.'),
    );
    assert_eq!(grid::transpose(&board), board.transpose());
    assert_eq!(grid::rotate_cw(&board), board.rotate_cw());
    let padded = grid::padded(&board, b'#');
    assert_eq!(padded, board.padded(b'#'));
    assert_eq!(grid::unpadded(&padded), padded.unpadded());
}

#[test]
fn random_grids_match_reference() {
    let mut rng = Rng(0x6772_6964_5f74_6573);
    for h in 0..=5 {
        for w in 0..=5 {
            for trial in 0..8 {
                let cells: Vec<u8> = (0..h * w).map(|_| b".#"[rng.next(2)]).collect();
                let nums: Vec<u16> = (0..h * w).map(|_| rng.next(100) as u16).collect();
                let board = Grid::from_vec(h, w, cells);
                let num_board = Grid::from_vec(h, w, nums);
                let starts = (h > 0 && w > 0)
                    .then(|| [(rng.next(h), rng.next(w)), (rng.next(h), rng.next(w))]);
                let result = catch_unwind(|| {
                    // 近傍・グラフ変換・BFS
                    for (dir_idx, dirs) in [Dirs::Four, Dirs::Eight].into_iter().enumerate() {
                        let mut expected_edges = vec![Vec::new(); h * w];
                        let mut edge_id = 0;
                        for r in 0..h {
                            for c in 0..w {
                                let p = (r, c);
                                let ref_ns = reference_neighbors(h, w, p, dirs);
                                assert_eq!(board.neighbors(p, dirs).collect::<Vec<_>>(), ref_ns);
                                for q in ref_ns {
                                    if board[p] == b'.' && board[q] == b'.' {
                                        expected_edges[board.id(p)].push(Edge {
                                            to: board.id(q),
                                            weight: (),
                                            id: edge_id,
                                        });
                                        edge_id += 1;
                                    }
                                }
                            }
                        }
                        let g = board.to_graph(dirs, |&c| c == b'.');
                        assert_eq!(g.vertex_count(), h * w);
                        assert_eq!(g.edge_count(), edge_id);
                        for (u, expected) in expected_edges.iter().enumerate() {
                            assert_eq!(g.edges(u), expected.as_slice());
                        }
                        if let Some(starts) = starts {
                            let start = starts[dir_idx];
                            assert_eq!(
                                g.bfs_distances([board.id(start)]),
                                reference_bfs(&board, dirs, start)
                            );
                        }
                    }

                    // transpose
                    let mut tr = vec![0; h * w];
                    for r in 0..h {
                        for c in 0..w {
                            tr[c * h + r] = num_board[(r, c)];
                        }
                    }
                    assert_eq!(num_board.transpose(), Grid::from_vec(w, h, tr));

                    // rotate_cw
                    let mut rot = vec![0; h * w];
                    for r in 0..h {
                        for c in 0..w {
                            rot[c * h + (h - 1 - r)] = num_board[(r, c)];
                        }
                    }
                    assert_eq!(num_board.rotate_cw(), Grid::from_vec(w, h, rot));

                    // padded
                    let border = 999;
                    let (ph, pw) = (h + 2, w + 2);
                    let mut pad = vec![border; ph * pw];
                    for r in 0..h {
                        for c in 0..w {
                            pad[(r + 1) * pw + (c + 1)] = num_board[(r, c)];
                        }
                    }
                    let expected_pad = Grid::from_vec(ph, pw, pad);
                    assert_eq!(num_board.padded(border), expected_pad);

                    // unpadded
                    if h >= 2 && w >= 2 {
                        let (uh, uw) = (h - 2, w - 2);
                        let mut unpad = vec![0; uh * uw];
                        for r in 0..uh {
                            for c in 0..uw {
                                unpad[r * uw + c] = num_board[(r + 1, c + 1)];
                            }
                        }
                        assert_eq!(num_board.unpadded(), Grid::from_vec(uh, uw, unpad));
                    }
                });
                if let Err(payload) = result {
                    eprintln!(
                        "h={h}, w={w}, trial={trial}, starts={starts:?}, board={board:?}, nums={num_board:?}"
                    );
                    resume_unwind(payload);
                }
            }
        }
    }
}

#[test]
fn degenerate_huge_empty_grids_run_in_constant_time() {
    let tall: Grid<u8> = Grid::from_vec(usize::MAX, 0, vec![]);
    let wide: Grid<u8> = Grid::from_vec(0, usize::MAX, vec![]);
    for (board, swapped) in [(&tall, &wide), (&wide, &tall)] {
        assert!(board.positions().next().is_none());
        assert_eq!(board.transpose(), *swapped);
        assert_eq!(board.rotate_cw(), *swapped);
        assert_eq!(
            board
                .to_graph_by(Dirs::Eight, |_, _| Some(()))
                .vertex_count(),
            0
        );
        assert_eq!(board.to_graph(Dirs::Four, |_| true).vertex_count(), 0);
    }
}

/// H = W = 1000 の全マス通行可能な盤面に対し、4 方向・8 方向それぞれの
/// `to_graph` と `bfs_distances` を計測する。
/// release ビルドで各 1 秒以内、dev ビルドで各 15 秒以内。
/// 実行環境: Linux x86_64、Intel(R) Xeon(R) CPU @ 2.00GHz、rustc 1.100.0。
#[test]
fn large_grid_to_graph_and_bfs_within_time_limit() {
    const H: usize = 1000;
    const W: usize = 1000;
    let board = Grid::from_vec(H, W, vec![b'.'; H * W]);
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 15 } else { 1 });

    for (dirs, expected_corner) in [(Dirs::Four, H + W - 2), (Dirs::Eight, H.max(W) - 1)] {
        let start = Instant::now();
        let graph = board.to_graph(dirs, |&c| c == b'.');
        let dist = graph.bfs_distances([0]);
        let elapsed = start.elapsed();
        assert_eq!(dist[board.id((H - 1, W - 1))], Some(expected_corner));
        eprintln!("{dirs:?} {H}×{W} to_graph + bfs_distances: {elapsed:?}");
        assert!(elapsed <= limit, "{dirs:?}: {elapsed:?}");
    }
}

use super::Submission;
use crate::distances::Rng;
use std::collections::VecDeque;
use std::fmt::Write;
use std::panic::{catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

const BFS_MODULES: &[&str] = &[
    "index_or_minus_one",
    "scanner",
    "grid",
    "monoid",
    "binary_power",
    "prime_field",
    "algebra",
    "breadth_first_search",
];
const DFS_MODULES: &[&str] = &["scanner", "grid", "depth_first_search"];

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

/// 実行環境: Linux x86_64、Intel(R) Xeon(R) CPU @ 2.00GHz、rustc 1.100.0、提出形は rustc --edition=2024 -O。
/// 制約上限（H = W = 1000 または H = 1, W = 10^6）の入力を入出力込みで release は 2 秒以内（dev では 10 秒以内）。
fn limit(release_secs: u64) -> Duration {
    Duration::from_secs(if cfg!(debug_assertions) {
        release_secs * 5
    } else {
        release_secs
    })
}

fn format_board(board: &[Vec<u8>]) -> String {
    let h = board.len();
    let w = board[0].len();
    let mut out = String::with_capacity(h * (w + 1) + 24);
    writeln!(out, "{h} {w}").unwrap();
    for row in board {
        out.push_str(std::str::from_utf8(row).unwrap());
        out.push('\n');
    }
    out
}

fn check_case(submission: &Submission, input: &str, expected: &str, large: bool, label: &str) {
    let result = catch_unwind(|| {
        let start = Instant::now();
        let actual = submission.run(input, limit(2));
        if large {
            eprintln!("{label}: {:?}", start.elapsed());
        }
        assert!(
            actual.split_whitespace().eq(expected.split_whitespace()),
            "{label}\n期待出力:\n{expected}\n実出力:\n{actual}"
        );
    });
    if let Err(err) = result {
        if !large {
            eprintln!("{label} 失敗した入力:\n{input}");
        }
        resume_unwind(err);
    }
}

fn naive_maze(board: &[Vec<u8>]) -> i64 {
    let (h, w) = (board.len(), board[0].len());
    let (mut s, mut t) = ((0, 0), (0, 0));
    for (r, row) in board.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                s = (r, c);
            }
            if cell == b'G' {
                t = (r, c);
            }
        }
    }
    let mut dist = vec![vec![-1_i64; w]; h];
    dist[s.0][s.1] = 0;
    let mut queue = VecDeque::from([s]);
    while let Some((r, c)) = queue.pop_front() {
        if (r, c) == t {
            return dist[r][c];
        }
        for (dr, dc) in FOUR {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if 0 <= nr && nr < h as isize && 0 <= nc && nc < w as isize {
                let (nr, nc) = (nr as usize, nc as usize);
                if board[nr][nc] != b'#' && dist[nr][nc] == -1 {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
    }
    -1
}

fn naive_mine_count(board: &[Vec<u8>]) -> String {
    let (h, w) = (board.len(), board[0].len());
    let mut out = String::with_capacity(h * (w + 1));
    for r in 0..h {
        for c in 0..w {
            if board[r][c] == b'*' {
                out.push('*');
            } else {
                let mut count = 0_u8;
                for (dr, dc) in EIGHT {
                    let (nr, nc) = (r as isize + dr, c as isize + dc);
                    if 0 <= nr
                        && nr < h as isize
                        && 0 <= nc
                        && nc < w as isize
                        && board[nr as usize][nc as usize] == b'*'
                    {
                        count += 1;
                    }
                }
                out.push((b'0' + count) as char);
            }
        }
        out.push('\n');
    }
    out
}

fn naive_rotate(board: &[Vec<u8>], k: usize) -> String {
    let (h, w) = (board.len(), board[0].len());
    let (oh, ow) = if k % 2 == 1 { (w, h) } else { (h, w) };
    let mut out = String::with_capacity(oh * (ow + 1));
    for r in 0..oh {
        for c in 0..ow {
            let (sr, sc) = match k % 4 {
                0 => (r, c),
                1 => (h - 1 - c, r),
                2 => (h - 1 - r, w - 1 - c),
                _ => (c, w - 1 - r),
            };
            out.push(board[sr][sc] as char);
        }
        out.push('\n');
    }
    out
}

fn naive_components(board: &[Vec<u8>]) -> usize {
    let (h, w) = (board.len(), board[0].len());
    let mut visited = vec![vec![false; w]; h];
    let mut count = 0;
    let mut stack = Vec::new();
    for r in 0..h {
        for c in 0..w {
            if board[r][c] != b'#' || visited[r][c] {
                continue;
            }
            count += 1;
            visited[r][c] = true;
            stack.push((r, c));
            while let Some((cr, cc)) = stack.pop() {
                for (dr, dc) in EIGHT {
                    let (nr, nc) = (cr as isize + dr, cc as isize + dc);
                    if 0 <= nr && nr < h as isize && 0 <= nc && nc < w as isize {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if board[nr][nc] == b'#' && !visited[nr][nc] {
                            visited[nr][nc] = true;
                            stack.push((nr, nc));
                        }
                    }
                }
            }
        }
    }
    count
}

fn naive_wall_break_bellman_ford(board: &[Vec<u8>]) -> usize {
    let (h, w) = (board.len(), board[0].len());
    let n = h * w;
    let mut dist = vec![usize::MAX; n];
    dist[0] = 0;
    for _ in 1..n {
        let mut updated = false;
        for r in 0..h {
            for c in 0..w {
                let u = r * w + c;
                if dist[u] == usize::MAX {
                    continue;
                }
                for (dr, dc) in FOUR {
                    let (nr, nc) = (r as isize + dr, c as isize + dc);
                    if 0 <= nr && nr < h as isize && 0 <= nc && nc < w as isize {
                        let (nr, nc) = (nr as usize, nc as usize);
                        let v = nr * w + nc;
                        let cost = usize::from(board[nr][nc] == b'#');
                        if dist[u] + cost < dist[v] {
                            dist[v] = dist[u] + cost;
                            updated = true;
                        }
                    }
                }
            }
        }
        if !updated {
            break;
        }
    }
    dist[n - 1]
}

fn reference_wall_break_01bfs(board: &[Vec<u8>]) -> usize {
    let (h, w) = (board.len(), board[0].len());
    let mut dist = vec![vec![usize::MAX; w]; h];
    dist[0][0] = 0;
    let mut deque = VecDeque::from([(0usize, 0usize)]);
    while let Some((r, c)) = deque.pop_front() {
        let d = dist[r][c];
        for (dr, dc) in FOUR {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if 0 <= nr && nr < h as isize && 0 <= nc && nc < w as isize {
                let (nr, nc) = (nr as usize, nc as usize);
                let cost = usize::from(board[nr][nc] == b'#');
                if d + cost < dist[nr][nc] {
                    dist[nr][nc] = d + cost;
                    if cost == 0 {
                        deque.push_front((nr, nc));
                    } else {
                        deque.push_back((nr, nc));
                    }
                }
            }
        }
    }
    dist[h - 1][w - 1]
}

fn naive_enclosed(board: &[Vec<u8>]) -> usize {
    let (h, w) = (board.len(), board[0].len());
    let mut outside = vec![vec![false; w]; h];
    let mut queue = VecDeque::new();
    for r in 0..h {
        for c in 0..w {
            if (r == 0 || r + 1 == h || c == 0 || c + 1 == w) && board[r][c] == b'.' {
                outside[r][c] = true;
                queue.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        for (dr, dc) in FOUR {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if 0 <= nr && nr < h as isize && 0 <= nc && nc < w as isize {
                let (nr, nc) = (nr as usize, nc as usize);
                if board[nr][nc] == b'.' && !outside[nr][nc] {
                    outside[nr][nc] = true;
                    queue.push_back((nr, nc));
                }
            }
        }
    }
    let mut count = 0;
    for r in 0..h {
        for c in 0..w {
            if board[r][c] == b'.' && !outside[r][c] {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn grid_maze() {
    let submission = Submission::compile("grid_maze", BFS_MODULES);
    submission.samples("grid_maze", |_, _| {});

    let mut rng = Rng(0x6772_6964_0001);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        if h * w < 2 {
            continue;
        }
        let mut board: Vec<Vec<u8>> = (0..h)
            .map(|_| {
                (0..w)
                    .map(|_| if rng.next(3) == 0 { b'#' } else { b'.' })
                    .collect()
            })
            .collect();
        let s = rng.next(h * w);
        let mut t = rng.next(h * w - 1);
        if t >= s {
            t += 1;
        }
        board[s / w][s % w] = b'S';
        board[t / w][t % w] = b'G';
        let input = format_board(&board);
        let expected = naive_maze(&board).to_string();
        check_case(&submission, &input, &expected, false, "grid_maze random");
    }

    // H = W = 1000: 乱択、全マス通行可能、1 本道の蛇行迷路（最短手数約 5·10^5）
    const N: usize = 1000;
    let mut rand_board: Vec<Vec<u8>> = (0..N)
        .map(|_| {
            (0..N)
                .map(|_| if rng.next(4) == 0 { b'#' } else { b'.' })
                .collect()
        })
        .collect();
    rand_board[0][0] = b'S';
    rand_board[N - 1][N - 1] = b'G';
    let expected = naive_maze(&rand_board).to_string();
    check_case(
        &submission,
        &format_board(&rand_board),
        &expected,
        true,
        "grid_maze 1000x1000 random",
    );

    let mut open_board = vec![vec![b'.'; N]; N];
    open_board[0][0] = b'S';
    open_board[N - 1][N - 1] = b'G';
    check_case(
        &submission,
        &format_board(&open_board),
        &(2 * (N - 1)).to_string(),
        true,
        "grid_maze 1000x1000 open",
    );

    let mut snake = vec![vec![b'#'; N]; N];
    for r in (0..N).step_by(2) {
        snake[r].fill(b'.');
    }
    for (idx, r) in (1..N - 1).step_by(2).enumerate() {
        let col = if idx % 2 == 0 { N - 1 } else { 0 };
        snake[r][col] = b'.';
    }
    snake[0][0] = b'S';
    snake[N - 2][0] = b'G';
    let expected_snake = (N / 2) * (N - 1) + (N / 2 - 1) * 2;
    assert_eq!(expected_snake, 500_498);
    check_case(
        &submission,
        &format_board(&snake),
        &expected_snake.to_string(),
        true,
        "grid_maze 1000x1000 snake",
    );
}

#[test]
fn grid_mine_count() {
    let submission = Submission::compile("grid_mine_count", &["scanner", "grid"]);
    submission.samples("grid_mine_count", |_, _| {});

    let mut rng = Rng(0x6772_6964_0002);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        let board: Vec<Vec<u8>> = (0..h)
            .map(|_| (0..w).map(|_| b".*"[rng.next(2)]).collect())
            .collect();
        let input = format_board(&board);
        let expected = naive_mine_count(&board);
        check_case(
            &submission,
            &input,
            &expected,
            false,
            "grid_mine_count random",
        );
    }
}

#[test]
fn grid_rotate() {
    let submission = Submission::compile("grid_rotate", &["scanner", "grid"]);
    submission.samples("grid_rotate", |_, _| {});

    let mut rng = Rng(0x6772_6964_0003);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        let k = rng.next(4);
        let board: Vec<Vec<u8>> = (0..h)
            .map(|_| (0..w).map(|_| b'a' + rng.next(26) as u8).collect())
            .collect();
        let mut input = format!("{h} {w} {k}\n");
        for row in &board {
            input.push_str(std::str::from_utf8(row).unwrap());
            input.push('\n');
        }
        let expected = naive_rotate(&board, k);
        check_case(&submission, &input, &expected, false, "grid_rotate random");
    }

    // H = 1, W = 10^6, K = 3
    let row: Vec<u8> = (0..1_000_000).map(|i| b'a' + (i % 26) as u8).collect();
    let mut input = String::with_capacity(1_000_032);
    input.push_str("1 1000000 3\n");
    input.push_str(std::str::from_utf8(&row).unwrap());
    input.push('\n');
    let expected = naive_rotate(&[row], 3);
    check_case(
        &submission,
        &input,
        &expected,
        true,
        "grid_rotate 1x1000000 k=3",
    );

    // H = W = 1000, K = 3
    const N: usize = 1000;
    let board: Vec<Vec<u8>> = (0..N)
        .map(|r| (0..N).map(|c| b'a' + ((r * 31 + c) % 26) as u8).collect())
        .collect();
    let mut input = String::with_capacity(N * (N + 1) + 32);
    writeln!(input, "{N} {N} 3").unwrap();
    for r in &board {
        input.push_str(std::str::from_utf8(r).unwrap());
        input.push('\n');
    }
    let expected = naive_rotate(&board, 3);
    check_case(
        &submission,
        &input,
        &expected,
        true,
        "grid_rotate 1000x1000 k=3",
    );
}

#[test]
fn grid_components() {
    let submission = Submission::compile("grid_components", DFS_MODULES);
    submission.samples("grid_components", |_, _| {});

    let mut rng = Rng(0x6772_6964_0004);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        let board: Vec<Vec<u8>> = (0..h)
            .map(|_| (0..w).map(|_| b".#"[rng.next(2)]).collect())
            .collect();
        let input = format_board(&board);
        let expected = naive_components(&board).to_string();
        check_case(
            &submission,
            &input,
            &expected,
            false,
            "grid_components random",
        );
    }

    const N: usize = 1000;
    let rand_board: Vec<Vec<u8>> = (0..N)
        .map(|_| (0..N).map(|_| b".#"[rng.next(2)]).collect())
        .collect();
    let expected = naive_components(&rand_board).to_string();
    check_case(
        &submission,
        &format_board(&rand_board),
        &expected,
        true,
        "grid_components 1000x1000 random",
    );

    let full_board = vec![vec![b'#'; N]; N];
    check_case(
        &submission,
        &format_board(&full_board),
        "1",
        true,
        "grid_components 1000x1000 full",
    );
}

#[test]
fn grid_wall_break() {
    let submission = Submission::compile("grid_wall_break", BFS_MODULES);
    submission.samples("grid_wall_break", |_, _| {});

    let mut rng = Rng(0x6772_6964_0005);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        let mut board: Vec<Vec<u8>> = (0..h)
            .map(|_| (0..w).map(|_| b".#"[rng.next(2)]).collect())
            .collect();
        board[0][0] = b'.';
        board[h - 1][w - 1] = b'.';
        let input = format_board(&board);
        let expected = naive_wall_break_bellman_ford(&board).to_string();
        check_case(
            &submission,
            &input,
            &expected,
            false,
            "grid_wall_break random",
        );
    }

    const N: usize = 1000;
    let mut rand_board: Vec<Vec<u8>> = (0..N)
        .map(|_| (0..N).map(|_| b".#"[rng.next(2)]).collect())
        .collect();
    rand_board[0][0] = b'.';
    rand_board[N - 1][N - 1] = b'.';
    let expected = reference_wall_break_01bfs(&rand_board).to_string();
    check_case(
        &submission,
        &format_board(&rand_board),
        &expected,
        true,
        "grid_wall_break 1000x1000 random",
    );

    let open_board = vec![vec![b'.'; N]; N];
    check_case(
        &submission,
        &format_board(&open_board),
        "0",
        true,
        "grid_wall_break 1000x1000 open",
    );
}

#[test]
fn grid_enclosed() {
    let submission = Submission::compile("grid_enclosed", BFS_MODULES);
    submission.samples("grid_enclosed", |_, _| {});

    let mut rng = Rng(0x6772_6964_0006);
    for _ in 0..80 {
        let h = 1 + rng.next(6);
        let w = 1 + rng.next(6);
        let board: Vec<Vec<u8>> = (0..h)
            .map(|_| (0..w).map(|_| b".#"[rng.next(2)]).collect())
            .collect();
        let input = format_board(&board);
        let expected = naive_enclosed(&board).to_string();
        check_case(
            &submission,
            &input,
            &expected,
            false,
            "grid_enclosed random",
        );
    }

    const N: usize = 1000;
    let rand_board: Vec<Vec<u8>> = (0..N)
        .map(|_| (0..N).map(|_| b".#"[rng.next(2)]).collect())
        .collect();
    let expected = naive_enclosed(&rand_board).to_string();
    check_case(
        &submission,
        &format_board(&rand_board),
        &expected,
        true,
        "grid_enclosed 1000x1000 random",
    );

    let open_board = vec![vec![b'.'; N]; N];
    check_case(
        &submission,
        &format_board(&open_board),
        "0",
        true,
        "grid_enclosed 1000x1000 open",
    );
}

#[test]
fn expanded_grid_keeps_free_functions_scoped() {
    let mut source = crate::expand::library(&["grid"]);
    assert!(source.contains("pub mod grid {\n"));
    assert!(source.contains("pub use grid::{Dirs, Grid};\n"));
    assert!(!source.contains("pub use grid::*;"));
    source.push_str(
        r#"
fn transpose() -> usize {
    42
}

fn main() {
    let board = Grid::from_vec(1, 2, vec![1, 2]);
    let rotated = grid::transpose(&board);
    assert_eq!(rotated, Grid::from_vec(2, 1, vec![1, 2]));
    assert_eq!(transpose(), 42);
}
"#,
    );
    Submission::compile_source("grid_scoped", &source).run("", Duration::from_secs(2));
}

use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let s = board.positions().find(|&p| board[p] == b'S').unwrap();
    let t = board.positions().find(|&p| board[p] == b'G').unwrap();
    let graph = board.to_graph(Dirs::Four, |&c| c != b'#');
    graph
        .bfs_distance([board.id(s)], board.id(t))
        .map_or(-1, |d| d as i64)
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

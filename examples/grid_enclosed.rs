use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes)).padded(b'.');
    let dist = board
        .to_graph(Dirs::Four, |&c| c == b'.')
        .bfs_distances([0]);
    board
        .positions()
        .filter(|&p| board[p] == b'.' && dist[board.id(p)].is_none())
        .count()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let graph = board.to_graph_by(Dirs::Four, |_, q| Some(u8::from(board[q] == b'#')));
    graph
        .zero_one_bfs_distance([0], board.id((h - 1, w - 1)))
        .unwrap()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

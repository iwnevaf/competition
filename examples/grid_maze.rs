use competition::{Dirs, Grid, IndexOrMinusOne, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let s = board.positions().find(|&p| board[p] == b'S').unwrap();
    let t = board.positions().find(|&p| board[p] == b'G').unwrap();
    let graph = board.to_graph(Dirs::Four, |&c| c != b'#');
    graph
        .bfs_distance([board.id(s)], board.id(t))
        .to_string_or_minus_one()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    let graph = board.to_graph(Dirs::Eight, |&c| c == b'#');
    let tree = graph.dfs(
        board
            .positions()
            .filter(|&p| board[p] == b'#')
            .map(|p| board.id(p)),
    );
    tree.depth
        .iter()
        .filter(|&&d| d == Some(0))
        .count()
        .to_string()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

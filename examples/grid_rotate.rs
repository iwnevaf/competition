use competition::{Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w, k) = (sc.usize(), sc.usize(), sc.usize());
    let mut board = Grid::from_rows(sc.vec(h, Scanner::chars));
    for _ in 0..k {
        board = board.rotate_cw();
    }
    let mut out = String::with_capacity(board.len() + board.height());
    for row in board.rows() {
        out.extend(row.iter().copied());
        out.push('\n');
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}

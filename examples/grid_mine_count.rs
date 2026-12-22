use competition::{Dirs, Grid, Scanner};

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let (h, _w) = (sc.usize(), sc.usize());
    let mut board = Grid::from_rows(sc.vec(h, Scanner::bytes));
    for p in board.positions() {
        if board[p] == b'.' {
            let count = board
                .neighbors(p, Dirs::Eight)
                .filter(|&q| board[q] == b'*')
                .count();
            board[p] = b'0' + count as u8;
        }
    }
    let mut out = String::with_capacity(board.len() + h);
    for row in board.rows() {
        out.push_str(std::str::from_utf8(row).unwrap());
        out.push('\n');
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}

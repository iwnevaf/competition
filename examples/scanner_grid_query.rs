use competition::Scanner;

fn solve(input: &str) -> String {
    let mut sc = Scanner::new(input);
    let h = sc.usize();
    sc.usize(); // W は使わない
    let grid = sc.vec(h, Scanner::chars);
    let mut out = String::new();
    for _ in 0..sc.usize() {
        out.push(grid[sc.usize1()][sc.usize1()]);
        out.push('\n');
    }
    out
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}

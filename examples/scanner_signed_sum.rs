use competition::Scanner;

fn solve(sc: &mut Scanner) -> i128 {
    let n = sc.usize();
    sc.i64s(n).into_iter().map(i128::from).sum::<i128>()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

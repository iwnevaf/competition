use competition::Scanner;

fn solve(sc: &mut Scanner) -> u64 {
    sc.u64() + sc.u64()
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

use competition::{FactorizeExt, Scanner};

fn solve(sc: &mut Scanner) -> String {
    let divisors = sc.u64().divisors();
    let list: Vec<String> = divisors.iter().map(u64::to_string).collect();
    format!("{}\n{}\n", divisors.len(), list.join(" "))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}

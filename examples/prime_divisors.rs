use competition::FactorizeExt;

fn solve(input: &str) -> String {
    let n: u64 = input.trim().parse().unwrap();
    let divisors = n.divisors();
    let list: Vec<String> = divisors.iter().map(u64::to_string).collect();
    format!("{}\n{}\n", divisors.len(), list.join(" "))
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}

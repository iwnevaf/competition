use competition::chmin;

/// 1 段または 2 段ずつ進み、着地した段の費用の合計を最小化する。
fn solve(input: &str) -> u64 {
    let mut tokens = input.split_whitespace();
    let n: usize = tokens.next().unwrap().parse().unwrap();
    let mut dp = vec![u64::MAX; n + 1];
    dp[0] = 0;
    for i in 1..=n {
        let cost: u64 = tokens.next().unwrap().parse().unwrap();
        for j in i.saturating_sub(2)..i {
            chmin!(dp[i], dp[j] + cost);
        }
    }
    dp[n]
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&input));
}

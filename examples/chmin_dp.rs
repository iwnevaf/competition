use competition::{Scanner, chmin};

/// 1 段または 2 段ずつ進み、着地した段の費用の合計を最小化する。
fn solve(sc: &mut Scanner) -> u64 {
    let n = sc.usize();
    let mut dp = vec![u64::MAX; n + 1];
    dp[0] = 0;
    for i in 1..=n {
        let cost = sc.u64();
        for j in i.saturating_sub(2)..i {
            chmin!(dp[i], dp[j] + cost);
        }
    }
    dp[n]
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    println!("{}", solve(&mut Scanner::new(input)));
}

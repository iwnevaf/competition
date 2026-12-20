use competition::{Scanner, last_true};

fn solve(sc: &mut Scanner) {
    let n = sc.u32();
    let x = last_true(1..n + 1, |m| {
        println!("? {m}");
        sc.string() == ">="
    })
    .unwrap();
    println!("! {x}");
}

fn main() {
    solve(&mut Scanner::interactive());
}

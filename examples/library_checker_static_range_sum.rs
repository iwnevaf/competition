use competition::{PrefixSumsExt, Scanner};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> Vec<i64> {
    let (n, q) = (sc.usize(), sc.usize());
    let prefix = (0..n).map(|_| sc.i64()).prefix_sums(0);

    (0..q)
        .map(|_| {
            let (l, r) = (sc.usize(), sc.usize());
            prefix[r] - prefix[l]
        })
        .collect()
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(&mut Scanner::new(input)) {
        writeln!(output, "{answer}")?;
    }
    output.flush()
}

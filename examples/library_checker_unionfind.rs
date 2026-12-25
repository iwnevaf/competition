use competition::{Scanner, UnionFind};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> io::Result<()> {
    let (n, q) = (sc.usize(), sc.usize());
    let mut uf = UnionFind::new(n);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for _ in 0..q {
        let (kind, u, v) = (sc.usize(), sc.usize(), sc.usize());
        if kind == 0 {
            uf.unite(u, v);
        } else {
            writeln!(out, "{}", u8::from(uf.same(u, v)))?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    solve(&mut Scanner::new(io::read_to_string(io::stdin())?))
}

use competition::UnionFind;
use std::io::{self, Write};

enum Query {
    Unite(usize, usize),
    Same(usize, usize),
}

fn solve(n: usize, queries: impl IntoIterator<Item = Query>) -> Vec<bool> {
    let mut uf = UnionFind::new(n);
    let mut answers = Vec::new();
    for query in queries {
        match query {
            Query::Unite(a, b) => uf.unite(a, b),
            Query::Same(a, b) => answers.push(uf.same(a, b)),
        }
    }
    answers
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut words = input.split_whitespace();
    let mut read = || words.next().unwrap().parse::<usize>().unwrap();
    let n = read();
    let q = read();
    let queries = (0..q).map(|_| {
        let (kind, a, b) = (read(), read(), read());
        match kind {
            0 => Query::Unite(a, b),
            1 => Query::Same(a, b),
            _ => unreachable!(),
        }
    });

    let mut output = io::BufWriter::new(io::stdout().lock());
    for answer in solve(n, queries) {
        writeln!(output, "{}", u8::from(answer))?;
    }
    output.flush()
}

use competition::{Graph, Scanner};
use std::io::{self, Write};

fn solve(sc: &mut Scanner) -> Vec<Vec<usize>> {
    let (n, m) = (sc.usize(), sc.usize());
    let g = Graph::undirected(n, (0..m).map(|_| (sc.usize(), sc.usize())));
    let tree = g.dfs(0..n);
    let mut components: Vec<Vec<usize>> = vec![];
    for v in tree.preorder {
        if tree.parent[v].is_none() {
            components.push(vec![]);
        }
        components.last_mut().unwrap().push(v);
    }
    for component in &mut components {
        component.sort_unstable();
    }
    components
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let components = solve(&mut Scanner::new(input));
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", components.len())?;
    for group in components {
        write!(out, "{}", group.len())?;
        for v in group {
            write!(out, " {v}")?;
        }
        writeln!(out)?;
    }
    out.flush()
}

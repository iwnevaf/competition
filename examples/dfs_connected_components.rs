use competition::Graph;
use std::io::{self, Write};

fn solve(input: &str) -> Vec<Vec<usize>> {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let g = Graph::undirected(
        n,
        (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap())),
    );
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
    let components = solve(&input);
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

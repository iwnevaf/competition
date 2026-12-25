use competition::{Graph, IndexOrMinusOne, Scanner};
use std::fmt::Write;

fn line(output: &mut String, values: impl IntoIterator<Item = impl std::fmt::Display>) {
    for (i, value) in values.into_iter().enumerate() {
        if i > 0 {
            output.push(' ');
        }
        write!(output, "{value}").unwrap();
    }
    output.push('\n');
}

fn solve(sc: &mut Scanner) -> String {
    let (n, m, directed, k) = (sc.usize(), sc.usize(), sc.usize() == 1, sc.usize());
    let roots = sc.usizes(k);
    let edges = (0..m).map(|_| (sc.usize(), sc.usize()));
    let g = if directed {
        Graph::directed(n, edges)
    } else {
        Graph::undirected(n, edges)
    };
    let tree = g.dfs(roots);
    let mut output = format!("{}\n", tree.preorder.len());
    line(&mut output, tree.preorder);
    line(&mut output, tree.postorder);
    for values in [tree.parent, tree.parent_edge, tree.depth] {
        line(
            &mut output,
            values.into_iter().map(|v| v.to_signed_or_minus_one()),
        );
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&mut Scanner::new(input)));
}

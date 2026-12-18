use competition::Graph;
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

fn solve(input: &str) -> String {
    let mut tokens = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());
    let n = tokens.next().unwrap();
    let m = tokens.next().unwrap();
    let directed = tokens.next().unwrap() == 1;
    let k = tokens.next().unwrap();
    let roots: Vec<_> = tokens.by_ref().take(k).collect();
    let edges = (0..m).map(|_| (tokens.next().unwrap(), tokens.next().unwrap()));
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
            values.into_iter().map(|v| v.map_or(-1, |v| v as i64)),
        );
    }
    output
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    print!("{}", solve(&input));
}

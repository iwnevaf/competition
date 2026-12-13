use competition::UnionFind;

#[test]
fn unites_components_and_keeps_duplicate_unions_idempotent() {
    let mut uf = UnionFind::new(5);
    assert!(uf.same(0, 0));
    assert!(!uf.same(0, 1));

    uf.unite(0, 1);
    uf.unite(2, 3);
    uf.unite(1, 3);
    uf.unite(2, 0);
    uf.unite(4, 4);

    assert!(uf.same(0, 2));
    assert!(uf.same(1, 3));
    assert!(!uf.same(3, 4));
    assert!(uf.same(4, 4));
}

#[test]
#[should_panic]
fn empty_union_find_has_no_valid_index() {
    let mut uf = UnionFind::new(0);
    uf.same(0, 0);
}

#[test]
#[should_panic]
fn same_rejects_an_out_of_range_index() {
    let mut uf = UnionFind::new(2);
    uf.same(2, 0);
}

#[test]
#[should_panic]
fn unite_rejects_an_out_of_range_index() {
    let mut uf = UnionFind::new(2);
    uf.unite(0, 2);
}

#[test]
fn matches_naive_component_labels_on_all_graphs_up_to_four_vertices() {
    for n in 0..=4 {
        let edges: Vec<_> = (0..n)
            .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
            .collect();

        for mask in 0..1 << edges.len() {
            let mut uf = UnionFind::new(n);
            let mut labels: Vec<_> = (0..n).collect();

            for (index, &(a, b)) in edges.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    uf.unite(a, b);
                    let old_label = labels[b];
                    let new_label = labels[a];
                    for label in &mut labels {
                        if *label == old_label {
                            *label = new_label;
                        }
                    }
                }
            }

            for a in 0..n {
                for b in 0..n {
                    assert_eq!(
                        uf.same(a, b),
                        labels[a] == labels[b],
                        "n={n}, mask={mask}, a={a}, b={b}"
                    );
                }
            }
        }
    }
}

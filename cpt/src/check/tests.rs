use super::check_manifest;

#[test]
fn keeps_dependencies_except_competition() {
    let manifest = "[package]\nname = \"c\"\ndefault-run = \"a\"\n\n[dependencies]\ncompetition = { path = \"../competition\" }\nproconio = \"=0.5.0\"\n\n[dependencies.num]\nversion = \"1\"\n\n[[bin]]\nname = \"a\"\npath = \"a.rs\"\n";
    assert_eq!(
        check_manifest(manifest).unwrap(),
        "[package]\nname = \"c\"\n\n[dependencies]\nproconio = \"=0.5.0\"\n\n[dependencies.num]\nversion = \"1\"\n\n\n[workspace]\n"
    );
}

#[test]
fn rejects_competition_table() {
    assert!(check_manifest("[dependencies.competition]\npath = \"..\"\n").is_err());
}

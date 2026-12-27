use prybar_workshop::item::Links;

#[test]
fn a_damaged_link_costs_only_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("links.txt");
    std::fs::write(&file, b"7\t/a\n\xff\xfe\n9\t/b\n").unwrap();
    let ids: Vec<u64> = Links::load(&file).0.into_keys().collect();
    assert_eq!(ids, [7, 9]);
}

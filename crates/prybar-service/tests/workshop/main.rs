use prybar_service::workshop::parse_ids;

fn ids(inputs: &[&str]) -> Option<Vec<u64>> {
    let owned: Vec<String> = inputs.iter().map(|s| s.to_string()).collect();
    parse_ids(&owned).ok()
}

#[test]
fn ids_and_links_are_accepted() {
    let link = "https://steamcommunity.com/sharedfiles/filedetails/?id=1234&searchtext=";
    assert_eq!(ids(&["1", link]), Some(vec![1, 1234]));
    assert_eq!(ids(&["5,6 7"]), Some(vec![5, 6, 7]));
    let both = "https://steamcommunity.com/sharedfiles/filedetails/?appid=4000&id=77";
    assert_eq!(ids(&[both]), Some(vec![77]));
}

#[test]
fn junk_is_refused() {
    for bad in [
        "abc",
        "12abc",
        "0",
        "-3",
        "?id=",
        "99999999999999999999999",
        "garbageid=5",
        "x?appid=4",
    ] {
        assert_eq!(ids(&[bad]), None, "{bad}");
    }
    assert_eq!(ids(&[]), None);
    assert_eq!(ids(&[" , "]), None);
}

use super::server::{done, serve};
use super::{key, make, quick, CLIP};
use crate::motion::online::place::join;
use crate::motion::online::Meshy;

const TAKEN: (u16, &str, &str) = (202, "", r#"{"id": "job-1"}"#);

fn ask(answers: &[(u16, &str, &str)]) -> (Result<Vec<u8>, String>, usize) {
    let (base, heard) = serve(answers);
    let mut m = Meshy::new(key());
    (m.web.base, m.patience) = (base, quick());
    let made = make(&m).map(|m| m.bvh);
    let orders = heard.lock().unwrap();
    let orders = orders.iter().filter(|r| r.starts_with("POST"));
    (made, orders.count())
}

/// A paid clip is not lost to a bad minute.
#[test]
fn looking_and_fetching_are_tried_again() {
    let (done, gone) = (done("BASE/clip.bvh"), (503, "", ""));
    let mut answers = vec![TAKEN];
    answers.extend([gone; 8]);
    answers.extend([
        (200, "", done.as_str()),
        gone,
        (429, "", ""),
        (200, "", CLIP),
    ]);
    assert_eq!(ask(&answers), (Ok(CLIP.into()), 1));
    let (why, orders) = ask(&[TAKEN, (200, "", &done), (404, "", "")]);
    let why = why.unwrap_err();
    assert!(why.contains("HTTP 404") && why.contains("job-1"), "{why}");
    assert_eq!(orders, 1);
}

/// Something in between may have given up after the order went through.
#[test]
fn a_broken_answer_to_an_order_is_no_refusal() {
    for status in [500, 502, 504, 408] {
        let (why, orders) = ask(&[(status, "", "")]);
        let why = why.unwrap_err();
        assert!(why.contains("may have been taken"), "{why}");
        assert_eq!(orders, 1);
    }
}

#[test]
fn a_place_is_meant_from_where_it_was_said() {
    let from = "https://assets.meshy.ai/a/b.bvh?x=/1";
    for (to, all) in [
        ("https://b.example/c", "https://b.example/c"),
        ("//b.example/c", "https://b.example/c"),
        ("/c?d=https://e", "https://assets.meshy.ai/c?d=https://e"),
        ("c.bvh", "https://assets.meshy.ai/a/c.bvh"),
    ] {
        assert_eq!(join(from, to), all);
    }
    assert_eq!(join("https://a.example", "c"), "https://a.example/c");
}

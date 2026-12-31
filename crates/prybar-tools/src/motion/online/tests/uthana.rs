use super::server::{serve, Heard};
use super::{key, make, quick, CLIP};
use crate::motion::online::Uthana;

const TAKEN: &str =
    r#"{"data": {"create_text_to_motion_job": {"job": {"id": "j1", "status": "PENDING"}}}}"#;
const DONE: &str =
    r#"{"data": {"job": {"status": "FINISHED", "result": {"result": {"id": "m1"}}}}}"#;

fn uthana(answers: &[(u16, &str, &str)]) -> (Uthana, Heard) {
    let (base, heard) = serve(answers);
    let mut u = Uthana::new(key());
    (u.web.base, u.patience) = (base, quick());
    (u, heard)
}

#[test]
fn a_clip_is_ordered_once_and_fetched() {
    let on = "Location: /files/m1.bvh\r\n";
    let busy = r#"{"data": {"job": {"status": "STARTED", "result": null}}}"#;
    let (u, heard) = uthana(&[
        (200, "", TAKEN),
        (200, "", busy),
        (200, "", DONE),
        (302, on, ""),
        (200, "", CLIP),
    ]);
    assert_eq!(make(&u).unwrap().bvh, CLIP.as_bytes());
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 5);
    // `printf 'msy_SeCrEt-123:' | base64`
    assert!(
        heard[0].contains("Basic bXN5X1NlQ3JFdC0xMjM6"),
        "{}",
        heard[0]
    );
    let body: serde_json::Value = serde_json::from_str(heard[0].lines().last().unwrap()).unwrap();
    let sent = serde_json::json!({ "prompt": "a person \"waves\"", "model": "text-to-motion-3.0", "length": 4.5 });
    assert_eq!(body["variables"], sent);
    assert!(heard[3]
        .starts_with("GET /motion/file/motion_viewer/cXi2eAP19XwQ/m1/bvh/motion.bvh?fps=30 "));
    assert!(heard[4].starts_with("GET /files/m1.bvh "));
}

/// GraphQL tells errors with status 200.
#[test]
fn errors_are_told() {
    let broke = r#"{"errors": [{"message": "Insufficient funds"}], "data": null}"#;
    let (u, heard) = uthana(&[(200, "", broke)]);
    assert!(make(&u).unwrap_err().contains("Insufficient funds"));
    assert_eq!(heard.lock().unwrap().len(), 1);
    let failed = r#"{"data": {"job": {"status": "FAILED", "result": {"exc": "too odd"}}}}"#;
    let (u, _) = uthana(&[(200, "", TAKEN), (200, "", failed)]);
    let said = make(&u).unwrap_err();
    assert!(said.contains("too odd") && said.contains("j1"), "{said}");
    let away = "Location: https://evil.example/m1.bvh\r\n";
    let (u, _) = uthana(&[(200, "", TAKEN), (200, "", DONE), (302, away, "")]);
    assert!(make(&u).unwrap_err().contains("evil.example"));
}

/// A server that hangs up has maybe taken the order.
#[test]
fn no_answer_is_not_asked_again() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut u = Uthana::new(key());
    u.web.base = format!("http://{}", listener.local_addr().unwrap());
    let count = std::thread::spawn(move || drop(listener.accept()));
    let said = make(&u).unwrap_err();
    count.join().unwrap();
    assert!(said.contains("may have been taken"), "{said}");
}

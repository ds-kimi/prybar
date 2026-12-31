use super::server::{done, serve, Heard};
use super::{key, make, quick, CLIP, SECRET};
use crate::motion::online::Meshy;

const TAKEN: (u16, &str, &str) = (202, "", r#"{"id": "job-1", "status": "PENDING"}"#);
const BUSY: (u16, &str, &str) = (200, "", r#"{"status": "IN_PROGRESS", "output": null}"#);

fn meshy(answers: &[(u16, &str, &str)]) -> (Meshy, Heard) {
    let (base, heard) = serve(answers);
    let mut m = Meshy::new(key());
    (m.web.base, m.patience) = (base, quick());
    (m, heard)
}

#[test]
fn a_clip_is_ordered_once_and_fetched() {
    let done = done("BASE/clip.bvh?pass=1");
    let gone = (503, "", "<html>");
    let (m, heard) = meshy(&[TAKEN, BUSY, gone, BUSY, (200, "", &done), (200, "", CLIP)]);
    assert_eq!(make(&m).unwrap().bvh, CLIP.as_bytes());
    let heard = heard.lock().unwrap();
    let orders = heard.iter().filter(|r| r.starts_with("POST")).count();
    assert_eq!((heard.len(), orders), (6, 1));
    assert!(heard[0].starts_with("POST /openapi/v2/text-to-motion "));
    let body = heard[0].lines().last().unwrap();
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    // Nothing but this is sent.
    let all =
        serde_json::json!({ "prompt": "a person \"waves\"", "duration": 4.5, "mode": "swift" });
    assert_eq!(body, all);
    assert!(heard[1].starts_with("GET /openapi/v2/tasks/job-1 "));
    assert!(heard[1].contains(&format!("Bearer {SECRET}")));
}

#[test]
fn refusals_say_what_to_do_and_hide_the_key() {
    let echo = format!(r#"{{"message": "bad key {SECRET}\n"}}"#);
    for (status, why) in [
        (401, "the key was refused (HTTP 401): bad key *** "),
        (402, "no credit"),
        (400, "HTTP 400: bad key ***"),
        (429, "too many"),
    ] {
        let (m, heard) = meshy(&[(status, "", &echo)]);
        let said = make(&m).unwrap_err();
        assert!(said.contains(why), "{said}");
        assert_eq!(heard.lock().unwrap().len(), 1, "asked once");
    }
}

/// From here on it may be paid, so the user is told where it is.
#[test]
fn a_job_that_goes_wrong_is_named() {
    let failed = r#"{"status": "FAILED", "task_error": {"message": "no idea"}}"#;
    let stranger = done("https://evil.example/clip.bvh");
    let fbx = r#"{"status": "SUCCEEDED", "output": {"motion_format": "fbx", "motion_url": "x"}}"#;
    for (answer, why) in [
        ((200, "", failed), "no idea"),
        ((200, "", stranger.as_str()), "evil.example"),
        ((200, "", fbx), "no BVH"),
        (BUSY, "not done after"),
        ((500, "", ""), "HTTP 500"),
        ((302, "Location: https://evil.example/\r\n", ""), "HTTP 302"),
    ] {
        let (m, heard) = meshy(&[TAKEN, answer]);
        let said = make(&m).unwrap_err();
        assert!(said.contains(why) && said.contains("job-1"), "{said}");
        let posts = heard
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.starts_with("POST"))
            .count();
        assert_eq!(posts, 1);
    }
    let (m, _) = meshy(&[(202, "", r#"{"id": "../../x"}"#)]);
    assert!(make(&m).unwrap_err().contains("may have been taken"));
}

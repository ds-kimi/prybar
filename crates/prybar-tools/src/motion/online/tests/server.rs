use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

/// Every request as it came: the first line, the headers, the body.
pub type Heard = Arc<Mutex<Vec<String>>>;

/// Answers one request after the other from `answers`, the last one again
/// and again: a status, a header line or nothing, and a body.
pub fn serve(answers: &[(u16, &str, &str)]) -> (String, Heard) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let own = |a: &(u16, &str, &str)| (a.0, a.1.replace("BASE", &base), a.2.replace("BASE", &base));
    let answers: Vec<_> = answers.iter().map(own).collect();
    let heard = Heard::default();
    let log = Arc::clone(&heard);
    std::thread::spawn(move || {
        for (i, stream) in listener.incoming().flatten().enumerate() {
            let (status, header, body) = &answers[i.min(answers.len() - 1)];
            log.lock().unwrap().push(request(&stream));
            answer(stream, *status, header, body);
        }
    });
    (base, heard)
}

fn request(stream: &TcpStream) -> String {
    let mut reader = BufReader::new(stream);
    let (mut all, mut long) = (String::new(), 0);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) <= 2 {
            break;
        }
        if let Some(n) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            long = n.trim().parse().unwrap();
        }
        all += &line;
    }
    let mut body = vec![0; long];
    reader.read_exact(&mut body).unwrap();
    all + &String::from_utf8(body).unwrap()
}

fn answer(mut stream: TcpStream, status: u16, header: &str, body: &str) {
    let long = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\nContent-Length: {long}\r\nConnection: close\r\n{header}\r\n{body}"
    );
}

/// A Meshy task whose clip is at `url`.
pub fn done(url: &str) -> String {
    format!(
        r#"{{"status": "SUCCEEDED", "output": {{"motion_format": "bvh", "motion_url": "{url}"}}}}"#
    )
}

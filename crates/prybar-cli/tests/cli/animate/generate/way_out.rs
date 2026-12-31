use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver};

/// The way out for every request: takes what is said first, refuses all.
pub fn way_out() -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    let (tell, heard) = channel();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            // It comes in pieces, up to an empty line.
            let (mut said, mut byte) = (Vec::new(), [0]);
            while !said.ends_with(b"\r\n\r\n") && s.read(&mut byte).is_ok_and(|n| n == 1) {
                said.push(byte[0]);
            }
            let _ = tell.send(String::from_utf8_lossy(&said).into_owned());
            let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
        }
    });
    (at, heard)
}

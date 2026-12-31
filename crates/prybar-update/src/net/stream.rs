use super::agent;
use crate::{Config, UpdateError};
use std::io::{Read, Write};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Duration;

/// Ends the reading thread of a download nobody waits for any more.
const LONGEST: Duration = Duration::from_secs(2 * 60 * 60);

/// A server may stay silent this many times `Config::timeout`: a mobile
/// link pauses for seconds in the middle of a good download.
const SILENCE: u32 = 4;

type Chunk = std::io::Result<Vec<u8>>;

/// Streams `url` into `out`, calling `progress(done, total)`; refuses more
/// than `max` bytes so a hostile server cannot fill the disk. A slow
/// download goes on as long as bytes arrive, a silent one is given up.
pub fn fetch_to(
    cfg: &Config,
    url: &str,
    max: u64,
    out: &mut dyn Write,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, UpdateError> {
    let resp = get(cfg, url)?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(UpdateError::Network(format!("HTTP {status} for {url}")));
    }
    let total = resp.body().content_length();
    let reader = resp.into_body().into_reader().take(max + 1);
    let (tx, rx) = sync_channel(4);
    std::thread::spawn(move || pump(reader, &tx));
    copy_capped(&rx, cfg.timeout * SILENCE, max, out, &mut |done| {
        progress(done, total)
    })
}

fn get(cfg: &Config, url: &str) -> Result<ureq::http::Response<ureq::Body>, UpdateError> {
    agent(cfg)
        .get(url)
        .config()
        .timeout_global(None)
        // A redirect must not leave the encrypted connection.
        .https_only(url.starts_with("https://"))
        .timeout_resolve(Some(cfg.timeout))
        .timeout_connect(Some(cfg.timeout))
        .timeout_recv_response(Some(cfg.timeout))
        .timeout_recv_body(Some(LONGEST))
        .build()
        .call()
        .map_err(|e| UpdateError::Network(e.to_string()))
}

/// Reads on its own thread, as a blocked read has no timeout of its own.
/// An empty chunk is the end.
fn pump(mut reader: impl Read, tx: &SyncSender<Chunk>) {
    loop {
        let mut buf = vec![0u8; 64 * 1024];
        let got = reader.read(&mut buf).map(|n| {
            buf.truncate(n);
            buf
        });
        let more = got.as_ref().is_ok_and(|b| !b.is_empty());
        if tx.send(got).is_err() || !more {
            return;
        }
    }
}

fn copy_capped(
    chunks: &Receiver<Chunk>,
    silence: Duration,
    max: u64,
    out: &mut dyn Write,
    progress: &mut dyn FnMut(u64),
) -> Result<u64, UpdateError> {
    let mut done = 0u64;
    loop {
        let chunk = chunks
            .recv_timeout(silence)
            .map_err(|_| UpdateError::Network("the server stopped sending".into()))?
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        if chunk.is_empty() {
            return Ok(done);
        }
        done += chunk.len() as u64;
        if done > max {
            return Err(UpdateError::TooLarge(max));
        }
        out.write_all(&chunk)?;
        progress(done);
    }
}

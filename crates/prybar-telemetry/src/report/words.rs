//! Unquoted paths, file names, addresses and long numbers.

/// `text` with each word that could name something replaced. A folder name
/// may hold spaces, so a path runs on to its last word with a separator or
/// a file extension, unless another path starts first.
pub fn plain_words(text: &str) -> String {
    let all: Vec<&str> = text.split_whitespace().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < all.len() {
        out.push(word(all[i]));
        let tail = &all[i + 1..];
        i += 1;
        if all[i - 1].contains(['/', '\\']) {
            let next = tail.iter().position(|w| starts_path(w));
            let same = &tail[..next.unwrap_or(tail.len())];
            let last = same
                .iter()
                .rposition(|w| w.contains(['/', '\\']) || is_file(w));
            i += last.map_or(0, |k| k + 1);
        }
    }
    out.join(" ")
}

fn starts_path(w: &str) -> bool {
    let w = w.trim_start_matches(['(', '[', '{', '<', '=']);
    w.starts_with(['/', '\\', '~']) || w.get(1..3).is_some_and(|s| s == ":\\" || s == ":/")
}

fn word(w: &str) -> String {
    // Emails, IP addresses and long numbers (SteamID64, workshop ids,
    // phone numbers) can point at a person; short numbers stay for context.
    let digits = w.bytes().filter(u8::is_ascii_digit).count();
    let is_ip = |p: &str| {
        let p = p.trim_end_matches(|c: char| !c.is_ascii_digit());
        p.matches('.').count() == 3 && p.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    };
    let stand_in = if w.contains(['/', '\\']) {
        "<path>"
    } else if w.contains('@') {
        "<email>"
    } else if digits >= 7 || w.split(':').any(is_ip) {
        "<number>"
    } else if is_file(w) {
        "<file>"
    } else {
        w
    };
    stand_in.into()
}

/// `crate.mdl`, `song.mp3`, `body.vvd:12`, but not `1.5`, `1.5f` or `v0.3`.
fn is_file(w: &str) -> bool {
    w.split([':', ',', ';', '=']).any(|part| {
        let bare = part.trim_end_matches(|c: char| !c.is_alphanumeric());
        bare.rsplit_once('.').is_some_and(|(stem, ext)| {
            let number = stem.bytes().all(|b| b.is_ascii_digit())
                && ext.starts_with(|c: char| c.is_ascii_digit());
            !number
                && (1..=5).contains(&ext.len())
                && ext.bytes().all(|b| b.is_ascii_alphanumeric())
                && ext.bytes().any(|b| b.is_ascii_alphabetic())
        })
    })
}

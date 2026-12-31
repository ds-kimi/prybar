use super::lines::Lines;
use super::{Channel, Joint};
use crate::{Error, MAX_JOINTS, MAX_NAME};

/// The skeleton after its first word, and how many numbers one frame has. No recursion: how deep
/// a file nests is up to whoever wrote it.
pub fn read(lines: &mut Lines<'_>) -> Result<(Vec<Joint>, usize), Error> {
    let (mut out, mut width) = (Vec::<Joint>::new(), 0);
    // The joints that are open; `None` is the end of a limb.
    let mut open: Vec<Option<usize>> = Vec::new();
    loop {
        let line = lines.next("a joint")?;
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let on = open.last().copied().flatten();
        match (word.to_ascii_uppercase().as_str(), on) {
            ("ROOT", None) | ("JOINT", Some(_)) if out.is_empty() || on.is_some() => {
                open.push(Some(out.len()));
                out.push(joint(lines, rest, (on, out.len()))?);
            }
            ("END", Some(_)) => open.push(None),
            ("{", _) => {}
            ("}", _) if open.pop().is_some() => {}
            ("OFFSET", Some(j)) => out[j].offset = offset(lines, rest)?,
            ("OFFSET", None) if !open.is_empty() => {}
            ("CHANNELS", Some(j)) if out[j].channels.is_empty() => {
                (out[j].channels, out[j].first) = (channels(lines, rest)?, width);
                width += out[j].channels.len();
            }
            ("MOTION", None) if open.is_empty() && width > 0 => return Ok((out, width)),
            _ => return Err(lines.broken("this does not belong here")),
        }
    }
}

/// Joint number `n`, on `parent`.
fn joint(
    lines: &Lines<'_>,
    name: &str,
    (parent, n): (Option<usize>, usize),
) -> Result<Joint, Error> {
    if n >= MAX_JOINTS {
        let why = format!("The BVH file has more than {MAX_JOINTS} joints");
        return Err(Error::Limit(why));
    }
    let name = name.trim();
    if name.is_empty() || name.len() > MAX_NAME {
        return Err(lines.broken("a joint has no name, or a very long one"));
    }
    Ok(Joint {
        name: name.into(),
        parent,
        ..Joint::default()
    })
}

fn offset(lines: &Lines<'_>, rest: &str) -> Result<[f64; 3], Error> {
    let all: Result<Vec<f32>, Error> = rest.split_whitespace().map(|w| lines.number(w)).collect();
    match all?[..] {
        [x, y, z] => Ok([x, y, z].map(f64::from)),
        _ => Err(lines.broken("OFFSET needs three numbers")),
    }
}

fn channels(lines: &Lines<'_>, rest: &str) -> Result<Vec<Channel>, Error> {
    let mut words = rest.split_whitespace();
    let count = words.next().and_then(|n| n.parse::<usize>().ok());
    let one = |w: &str| {
        let w = w.to_ascii_lowercase();
        let axis = "xyz".find(w.chars().next()?)?;
        match &w[1..] {
            "position" => Some(Channel::Move(axis)),
            "rotation" => Some(Channel::Turn(axis)),
            _ => None,
        }
    };
    let all: Option<Vec<Channel>> = words.take(7).map(one).collect();
    let all = all.filter(|a| Some(a.len()) == count && a.len() <= 6);
    all.ok_or_else(|| lines.broken("CHANNELS needs a count and as many Xposition, Zrotation ..."))
}

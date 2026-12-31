use crate::bake::names::{Names, Space};
use crate::bake::plan::inside;
use crate::spec::Keep;
use crate::{Error, Spec};

/// One `follow` entry with its bones found.
#[derive(Debug, Clone)]
pub struct Taken {
    pub bones: Vec<usize>,
    pub by: Space,
    pub from: f64,
    pub till: f64,
    pub keep: Keep,
    pub seat: Option<f64>,
}

impl Taken {
    pub fn all(spec: &Spec, names: &Names<'_>, seconds: f64) -> Result<Vec<Taken>, Error> {
        let one = |(i, f): (usize, &crate::spec::Follow)| {
            let at = format!("follow[{i}]");
            let by = names.space(&format!("{at}.to"), &f.to)?;
            let find = |b: &String| names.bone(&format!("{at}.bones"), b);
            let bones: Vec<usize> = f.bones.iter().map(find).collect::<Result<_, _>>()?;
            if let Space::Bone(b) = by {
                if bones.contains(&b) {
                    let why = format!("{:?} cannot follow itself", f.to);
                    return Err(Error::spec(at, why));
                }
            }
            let from = f.from.unwrap_or(0.0);
            inside(&format!("{at}.from"), from, seconds)?;
            if let Some(t) = f.till {
                inside(&format!("{at}.till"), t, seconds)?;
            }
            Ok(Taken {
                bones,
                by,
                from,
                // Held at the very end is held for good.
                till: f.till.filter(|t| *t < seconds).unwrap_or(f64::INFINITY),
                keep: f.keep,
                seat: f.seat,
            })
        };
        spec.follow.iter().enumerate().map(one).collect()
    }
}

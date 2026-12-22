use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Decompile, rebuild with studiomdl, re-parse.
    Qc,
    /// Export to glTF, through Blender and back, compare the glTFs.
    Gltf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub mode: Mode,
    /// Models per package (`qc` mode).
    pub count: usize,
    pub out: PathBuf,
    /// `<package>:<inner path>` or `.mdl` files (`gltf` mode).
    pub models: Vec<String>,
    /// Also export `$includemodel` sequences. Off by default: Blender
    /// needs minutes for the 376 of a citizen, seconds for its own.
    pub includes: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            mode: Mode::Qc,
            count: 25,
            out: "target/roundtrip".into(),
            models: Vec::new(),
            includes: false,
        }
    }
}

/// `[count] [report dir] [--mode qc|gltf] [--model REF]... [--includes]`.
pub fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    let (mut args, mut plain) = (args, Vec::new());
    while let Some(a) = args.next() {
        match a.as_str() {
            "--mode" => match args.next().as_deref() {
                Some("qc") => out.mode = Mode::Qc,
                Some("gltf") => out.mode = Mode::Gltf,
                _ => return Err("--mode is qc or gltf".into()),
            },
            "--model" => out.models.push(args.next().ok_or("--model needs a value")?),
            "--includes" => out.includes = true,
            _ if a.starts_with("--") => return Err(format!("unknown option {a}")),
            _ => plain.push(a),
        }
    }
    if out.mode == Mode::Qc && (out.includes || !out.models.is_empty()) {
        return Err("--model and --includes need --mode gltf".into());
    }
    let mut plain = plain.into_iter();
    if let Some(n) = plain.next() {
        out.count = n.parse().map_err(|_| format!("bad count {n}"))?;
    }
    out.out = plain.next().map_or(out.out, PathBuf::from);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{parse, Mode};

    #[test]
    fn old_form_and_gltf_form() {
        let run = |s: &str| parse(s.split_whitespace().map(str::to_owned));
        let old = run("7 some/dir").unwrap();
        assert_eq!((old.mode, old.count), (Mode::Qc, 7));
        assert_eq!(old.out.to_str(), Some("some/dir"));
        let new = run("--mode gltf --model a.mdl --model b.mdl").unwrap();
        assert_eq!((new.mode, new.models.len()), (Mode::Gltf, 2));
        assert!(run("--mode obj").is_err());
        assert!(run("--model a.mdl").is_err());
        assert!(run("--frobnicate").is_err());
    }
}

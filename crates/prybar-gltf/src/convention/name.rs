/// A body group node name taken apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceName<'a> {
    pub part: &'a str,
    pub choice: &'a str,
    pub lod: usize,
}

/// `<body part>/<choice>[/lodN]`, the suffix only for N >= 1.
pub fn choice_name(part: &str, choice: &str, lod: usize) -> String {
    match lod {
        0 => format!("{part}/{choice}"),
        n => format!("{part}/{choice}/lod{n}"),
    }
}

/// Inverse of [`choice_name`]. A choice may hold slashes (Source keeps
/// the path of the SMD it came from), so the LOD is split off the right
/// and the body part off the left. `None` when either name is empty.
pub fn parse_choice(name: &str) -> Option<ChoiceName<'_>> {
    let (base, lod) = split_lod(name).unwrap_or((name, 0));
    let (part, choice) = base.split_once('/')?;
    let found = ChoiceName { part, choice, lod };
    (!part.is_empty() && !choice.is_empty()).then_some(found)
}

/// Only digits as the writer prints them count, and only when a body
/// part and a choice are left: in `body/lod1` it is the choice's name.
fn split_lod(name: &str) -> Option<(&str, usize)> {
    let (base, digits) = name.rsplit_once("/lod")?;
    let lod: usize = digits.parse().ok()?;
    (lod > 0 && digits == lod.to_string() && base.contains('/')).then_some((base, lod))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_back_as_written() {
        let cases = [
            ("body", "a", 0),
            ("body", "a", 3),
            ("body", "dir/head.smd", 2),
            ("body", "lod1", 0),
            ("body", "lod1", 1),
        ];
        for (part, choice, lod) in cases {
            let name = choice_name(part, choice, lod);
            assert_eq!(parse_choice(&name), Some(ChoiceName { part, choice, lod }));
        }
        assert_eq!(parse_choice("a/b/lod0").unwrap().choice, "b/lod0");
        assert_eq!(parse_choice("a/b/lod01").unwrap().choice, "b/lod01");
        for bad in ["cube", "/a", "a/", "/"] {
            assert_eq!(parse_choice(bad), None);
        }
    }
}

/// The longest entity looked for, `&` and `;` left out.
const MAX: usize = 8;

/// HTML entities turned into their characters, in one pass so text that
/// spells an entity (`&amp;lt;`) stays as it was written.
pub fn decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let end = rest.bytes().take(MAX + 1).position(|b| b == b';');
        match end.and_then(|e| Some((one(&rest[..e])?, e))) {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => out.push('&'),
        }
    }
    out.push_str(rest);
    out
}

/// Numbers are read in full: PHP pages write `'` as `&#039;`.
fn one(name: &str) -> Option<char> {
    let code = match name {
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        "quot" => return Some('"'),
        "apos" => return Some('\''),
        "nbsp" => return Some(' '),
        "amp" => return Some('&'),
        _ => name.strip_prefix('#')?,
    };
    let number = match code.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => code.parse(),
    };
    char::from_u32(number.ok()?).filter(|c| !c.is_control())
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_numbers_and_broken_ones() {
        let all = "it&#039;s &#39;a&#39; &#x27;b&#X27; &lt;&gt;&quot;&nbsp;&apos;";
        assert_eq!(super::decode(all), "it's 'a' 'b' <>\" '");
        for same in [
            "a & b", "&", "&;", "&#;", "&#0;", "&#xD800;", "&é;", "&nope;",
        ] {
            assert_eq!(super::decode(same), same);
        }
        assert_eq!(super::decode("&amp;lt; &amp;amp;"), "&lt; &amp;");
    }
}

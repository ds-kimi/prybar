use crate::qc::statement::Statement;

const TWICE: &str = "moves or turns the model as it compiles, which the file already shows: it \
     would happen twice. Take it out of the QC";

/// A warning for each command that places the model anew and that writing
/// its files cannot undo.
pub fn turned(all: &[Statement]) -> Vec<String> {
    let mut out = Vec::new();
    for s in all {
        let odd = match s.command.as_str() {
            "$origin" => s.words.iter().find(|w| {
                let number: Result<f32, _> = w.text.parse();
                number.is_ok_and(|n| n != 0.0)
            }),
            "$upaxis" => s
                .words
                .first()
                .filter(|w| !w.text.eq_ignore_ascii_case("z")),
            "$body" | "$model" | "$bodygroup" => {
                let mut words = s.words.iter().skip(2);
                words.find(|w| w.is("scale") || w.is("reverse"))
            }
            _ => None,
        };
        let what = |w: &crate::qc::token::Token| match s.command.starts_with("$body") {
            true => format!("{}: {:?} {TWICE}", w.at(), w.text),
            false => format!("{}: {} {TWICE}", w.at(), s.command),
        };
        out.extend(odd.map(what));
    }
    out
}

/// `$modelname` from a file someone else made: studiomdl writes the model
/// there, so parts that lead out of the game's `models/` are dropped.
pub fn model_name(s: &str) -> String {
    let path = s.replace('\\', "/");
    let inside = |p: &&str| !matches!(*p, "" | "." | "..") && !p.contains([':', '\0']);
    let parts: Vec<&str> = path.split('/').filter(inside).collect();
    // No name at all is left for the user to see.
    match parts.is_empty() && !s.is_empty() {
        true => "model.mdl".to_owned(),
        false => parts.join("/"),
    }
}

/// `$includemodel` from the path an MDL holds: studiomdl puts `models/`
/// before what it reads, so with it the game would look in `models/models/`.
pub fn inside_models(path: &str) -> &str {
    let first = path.get(..7).unwrap_or_default().replace('\\', "/");
    match first.eq_ignore_ascii_case("models/") {
        true => &path[7..],
        false => path,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_include_is_named_from_models() {
        let path = super::inside_models;
        assert_eq!(path("models/a/b.mdl"), "a/b.mdl");
        assert_eq!(path("Models\\b.mdl"), "b.mdl");
        assert_eq!(path("a/models/b.mdl"), "a/models/b.mdl");
        assert_eq!(path("modèles/b.mdl"), "modèles/b.mdl");
    }

    #[test]
    fn a_model_name_stays_in_the_game() {
        let name = super::model_name;
        assert_eq!(name("props_c17\\Drum.mdl"), "props_c17/Drum.mdl");
        assert_eq!(name("..\\../a/../b.mdl"), "a/b.mdl");
        assert_eq!(name("C:\\x\\b.mdl"), "x/b.mdl");
        assert_eq!(name("/etc/b.mdl"), "etc/b.mdl");
        assert_eq!(name("../.."), "model.mdl");
    }
}

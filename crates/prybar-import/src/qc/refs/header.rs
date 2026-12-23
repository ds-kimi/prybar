use prybar_mdl::ir::ModelIr;

use crate::qc::statement::Statement;

/// The model's name and material folders are the QC's: the materials
/// written with it must land where it looks for them.
pub fn header(all: &[Statement], ir: &mut ModelIr) {
    let of = |command: &'static str| all.iter().filter(move |s| s.command == command);
    let words = |s: &Statement| s.words.first().map(|w| w.text.replace('\\', "/"));
    if let Some(name) = of("$modelname").filter_map(words).next_back() {
        ir.name = name;
    }
    let folders: Vec<String> = of("$cdmaterials").filter_map(words).collect();
    if !folders.is_empty() {
        ir.material_dirs = folders;
    }
}

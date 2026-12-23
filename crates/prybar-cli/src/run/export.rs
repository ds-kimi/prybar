use super::batch_code;
use crate::cli::{ExportArgs, FormatArg, UnitsArg};
use crate::output::Output;
use prybar_service::model::{self, ExportFormat, ExportOptions, ExportReport};
use prybar_service::Result;
use std::fmt::Write;

pub fn export(a: &ExportArgs, out: &Output) -> Result<u8> {
    let opts = ExportOptions {
        with: a.with.clone(),
        out: a.out.clone(),
        recursive: a.recursive,
        flat: a.flat,
        format: match a.format {
            FormatArg::Glb => ExportFormat::Glb,
            FormatArg::Gltf => ExportFormat::Gltf,
        },
        gltf: model::GltfOptions {
            units: match a.units {
                UnitsArg::Meters => model::GltfUnits::Meters,
                UnitsArg::Source => model::GltfUnits::Source,
            },
            lods: a.lods,
            no_animations: a.no_animations,
            all_sequences: a.all_sequences,
            physics: a.physics,
            ..Default::default()
        },
        no_includes: a.no_includes,
        cancel: None,
    };
    let report = model::export(&a.inputs, &opts, &|m| {
        out.progress(&format!("exporting {m}"))
    })?;
    out.emit(&report, text);
    Ok(batch_code(report.models.len(), &report.failures))
}

fn text(r: &ExportReport) -> String {
    let mut s = String::new();
    for m in &r.models {
        let _ = writeln!(
            s,
            "ok   {} -> {} ({} bytes)",
            m.input,
            m.file.display(),
            m.bytes
        );
        for i in &m.included {
            let _ = writeln!(s, "     {} sequences from {}", i.sequences, i.path);
        }
        for n in &m.notes {
            let _ = writeln!(s, "     note: {n}");
        }
    }
    for f in &r.failures {
        let _ = writeln!(s, "fail {}: {}", f.input, f.error);
    }
    for w in &r.warnings {
        let _ = writeln!(s, "warn {w}");
    }
    s
}

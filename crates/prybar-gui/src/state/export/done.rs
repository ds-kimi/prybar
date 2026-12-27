//! What the export, render and bundle jobs build and apply.

use std::path::{Path, PathBuf};

use gpui::Context;
use prybar_service::model::{
    self, ExportFormat, ExportOptions, GltfOptions, GltfUnits, RenderOptions,
};

use super::{Panel, Shot};
use crate::state::batch::{Batches, ItemState};
use crate::state::{AppState, ToastKind};

/// The service options the switches stand for.
pub(super) fn options(x: &Panel, b: &Batches, out: PathBuf) -> ExportOptions {
    let units = if x.source_units {
        GltfUnits::Source
    } else {
        GltfUnits::Meters
    };
    ExportOptions {
        with: None,
        out,
        recursive: !b.shallow,
        flat: b.flat,
        format: if x.text {
            ExportFormat::Gltf
        } else {
            ExportFormat::Glb
        },
        gltf: GltfOptions {
            units,
            lods: x.lods,
            physics: x.physics,
            no_animations: x.no_animations,
            ..Default::default()
        },
        no_includes: x.no_includes,
        cancel: Some(b.export.cancel.clone()),
    }
}

/// Renders, saves next to the other outputs and keeps the PNG bytes.
pub(super) fn shot(arg: &str, opts: &RenderOptions, out: &Path) -> Result<Shot, String> {
    let r = model::render(arg, opts).map_err(|e| e.to_string())?;
    let stem = Path::new(arg.rsplit(':').next().unwrap_or(arg)).file_stem();
    let name = stem.map_or("model".into(), |s| s.to_string_lossy().into_owned());
    let file = out.join(format!("{name}.png"));
    model::save_png(&file, &r.png).map_err(|e| e.to_string())?;
    let png = gpui::Image::from_bytes(gpui::ImageFormat::Png, r.png);
    Ok(Shot {
        image: std::sync::Arc::new(png),
        file,
        triangles: r.report.triangles,
        missing: r.report.missing,
    })
}

pub(super) fn exported(
    s: &mut AppState,
    result: Result<model::ExportReport, String>,
    cx: &mut Context<AppState>,
) {
    let report = match result {
        Ok(r) => r,
        Err(e) => {
            s.batch.export.fail(&e);
            return s.toast(ToastKind::Error, e, cx);
        }
    };
    for m in &report.models {
        s.batch.export.mark(&m.input, ItemState::Done);
    }
    for f in &report.failures {
        let state = match f.error.as_str() {
            model::CANCELLED => ItemState::Cancelled,
            e => ItemState::Failed(e.to_owned()),
        };
        s.batch.export.mark(&f.input, state);
    }
    let msg = format!(
        "Exported {} model(s), {} failed",
        report.models.len(),
        report.failures.len()
    );
    s.toast(ToastKind::Info, msg, cx);
}

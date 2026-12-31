use prybar_scene::material::Textures;
use prybar_scene::mesh::Scene;

use super::framing::{aimed, outer};
use super::plan::{plan, Plan};
use super::stage::{Sheet, Stage};
use super::{gif, times, trail, Film, Filmed, Take, Trail};
use crate::surface::Surfaces;
use crate::{pick, report, surface, Options, Render, Report};

/// Poses that decide the camera, besides the cells.
const FRAMED: u32 = 64;

/// Draws `takes` over time. Fails as [`crate::render`] does, and when a
/// sequence has no frames or a time is past the end.
pub fn film(
    takes: &[Take],
    film: &Film,
    opts: &Options,
    textures: &mut dyn Textures,
) -> Result<Filmed, String> {
    let first = takes.first().ok_or("There is no sequence to show")?;
    report::check(opts)?;
    let mut notes = pick::check(first.ir, &opts.pick)?;
    let scene = prybar_scene::mesh::build(first.ir, &opts.pick)?;
    let p = plan(takes, film, opts)?;
    notes.extend(p.note.clone());
    let mut surfaces = surface::load(first.ir, &scene, textures);
    if opts.plain {
        surfaces.plain();
    }
    let (stage, outer) = stage((takes, film, opts), &p, (&scene, &surfaces))?;
    let sheet = stage.sheet(&p.cells, p.side, film.cells.is_none())?;
    let moving = film
        .gif
        .then(|| gif::gif(&stage, &times::gif(p.range, &p.clocks)));
    let (gif, trails) = (moving.transpose()?, stage.trails);
    let mut report = Report::new(first.ir, (&scene, &outer), opts, surfaces);
    report.notes.extend(notes);
    report.sequence = Some(first.name.to_owned());
    let render = filled(report, sheet, trails);
    Ok(Filmed { render, gif })
}

/// Everything that does not change over time.
fn stage<'a>(
    (takes, film, opts): (&'a [Take<'a>], &Film, &'a Options),
    p: &'a Plan,
    (scene, surfaces): (&'a Scene, &'a Surfaces),
) -> Result<(Stage<'a>, Vec<f32>), String> {
    let trails = trail::all((takes, &p.clocks), (&film.trails, &opts.marks), p.range)?;
    let mut framed = times::even(p.range, &p.clocks, FRAMED);
    framed.extend(&p.cells);
    let (shots, outer) = outer((takes, &p.clocks), scene, opts, &framed)?;
    let stage = Stage {
        scene,
        surfaces,
        takes,
        clocks: &p.clocks,
        opts,
        views: aimed(shots, &outer, &trails)?,
        trails,
        range: p.range,
    };
    Ok((stage, outer))
}

/// The report with what the sheet and the trails add.
fn filled(mut report: Report, s: Sheet, trails: Vec<Vec<Trail>>) -> Render {
    report.notes.extend(s.note);
    (report.width, report.height) = (s.image.width, s.image.height);
    (report.views, report.markers) = (s.views, s.markers);
    report.trails = trails.into_iter().flatten().collect();
    Render {
        image: s.image,
        report,
    }
}

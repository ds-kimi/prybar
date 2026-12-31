use prybar_scene::material::Textures;
use prybar_scene::mesh::Scene;

use super::framing::{aimed, outer};
use super::held::Held;
use super::plan::{plan, Plan};
use super::stage::{Kind, Sheet, Stage};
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
    // The one asked for; those before it are there to compare.
    let main = takes.last().ok_or("There is no sequence to show")?;
    report::check(opts)?;
    let mut notes = pick::check(main.ir, &opts.pick)?;
    let scene = prybar_scene::mesh::build(main.ir, &opts.pick)?;
    let p = plan(takes, film, opts)?;
    notes.extend(p.note.clone());
    notes.extend(trail::hidden((main, &p.clocks), &p.cells, &scene.bounds));
    let mut surfaces = surface::load(main.ir, &scene, textures);
    if opts.plain {
        surfaces.plain();
    }
    let marks = Held::new(&opts.marks, main, p.start());
    let (stage, outer) = stage((takes, film, opts), &p, (&scene, &surfaces, &marks))?;
    let kind = film.cells.map_or(Kind::Still, |_| Kind::Strip);
    let sheet = stage.sheet(&p.cells, p.side, kind)?;
    let moving = film.gif.then(|| gif::gif(&stage, &p.moving));
    let (gif, trails) = (moving.transpose()?, stage.trails);
    let mut report = Report::new(main.ir, (&scene, &outer), opts, surfaces);
    report.notes.extend(notes);
    report.sequence = Some(main.name.to_owned());
    let render = filled(report, sheet, trails);
    Ok(Filmed { render, gif })
}

/// Everything that does not change over time.
fn stage<'a>(
    (takes, film, opts): (&'a [Take<'a>], &Film, &'a Options),
    p: &'a Plan,
    (scene, surfaces, marks): (&'a Scene, &'a Surfaces, &'a Held),
) -> Result<(Stage<'a>, Vec<f32>), String> {
    let trails = trail::all((takes, &p.clocks), (&film.trails, marks), p.range)?;
    let mut framed = times::even(p.range, &p.clocks, FRAMED);
    framed.extend(&p.cells);
    framed.extend(p.moving.iter().map(|m| m.0));
    let (shots, outer) = outer((takes, &p.clocks), (scene, marks), opts, &framed)?;
    let stage = Stage {
        scene,
        surfaces,
        takes,
        clocks: &p.clocks,
        opts,
        marks,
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

use super::{mark, pick, MotionOptions};
use crate::Result;
use prybar_mdl::ir::ModelIr;
use prybar_render::{Background, Options};
use std::path::PathBuf;

/// Behind annotated pictures when no background is asked for: a client
/// may show transparent as black, and most weapons are nearly black.
pub const BACKDROP: [u8; 4] = [176, 196, 222, 255];

#[derive(Debug, Clone, PartialEq)]
pub struct RenderOptions {
    /// Square image side in pixels (16 to 4096).
    pub size: u32,
    /// Degrees; 0 looks at the front of a Half-Life 2 character.
    pub yaw: f32,
    /// Degrees above the ground.
    pub pitch: f32,
    /// `<part>=<choice>`, each a name or an index.
    pub bodygroups: Vec<String>,
    pub skin: usize,
    pub lod: usize,
    /// Sequence name or index; bind pose when `None`.
    pub sequence: Option<String>,
    pub frame: f32,
    /// Views around the model (1 to 16) laid out as a contact sheet.
    pub grid: u32,
    /// Opaque RGBA background; transparent when `None`.
    pub background: Option<[u8; 4]>,
    /// Folder searched before the model's tree and the games (`--with`),
    /// to preview textures that are not packed yet.
    pub with: Option<PathBuf>,
    /// Cells of the sheet by name, instead of `grid`: exact views without
    /// perspective (`+x`, `-x`, `+y`, `-y`, `top`, `bottom`), `3d`, or
    /// `quad` (+x, -y, top, 3d) and `all` (the six exact ones). `eye` or
    /// `eye:<fov>` is a view model as the player sees it.
    pub views: Vec<String>,
    /// Aim at `x,y,z`, or at a mark, attachment, `origin` or bone.
    pub focus: Option<String>,
    /// Units across the picture at the focus.
    pub span: Option<f32>,
    /// Leave out what is more than this many units in front of the focus.
    pub slice: Option<f32>,
    /// Light grey instead of the textures.
    pub plain: bool,
    /// Kinds of positions to mark (`attachments`, `origin`, `bones`,
    /// `hitboxes`, `hull`, `eye`, `illum`, `all`).
    pub show: Vec<String>,
    /// The caller's own points, `[name=]x,y,z[@bone]`.
    pub marks: Vec<String>,
    /// Numbered unit grid; without `views` it means `quad`.
    pub ruler: bool,
    /// Do not look for `sequence` in the model's `$includemodel` files
    /// (`--no-includes`); by default a sequence the model lacks is.
    pub no_includes: bool,
    /// Shows the sequence over time.
    pub motion: MotionOptions,
}

impl Default for RenderOptions {
    fn default() -> Self {
        let d = Options::default();
        Self {
            size: d.size,
            yaw: d.yaw,
            pitch: d.pitch,
            bodygroups: Vec::new(),
            skin: 0,
            lod: 0,
            sequence: None,
            frame: 0.0,
            grid: d.grid,
            background: None,
            with: None,
            views: Vec::new(),
            focus: None,
            span: None,
            slice: None,
            plain: false,
            show: Vec::new(),
            marks: Vec::new(),
            ruler: false,
            no_includes: false,
            motion: MotionOptions::default(),
        }
    }
}

impl RenderOptions {
    /// Whether anything is drawn over the model or seen without
    /// perspective, so the picture is to be read, not used as art.
    pub fn annotated(&self) -> bool {
        self.ruler
            || self.slice.is_some()
            || self.plain
            || self.motion.any()
            || ![&self.views, &self.show, &self.marks]
                .iter()
                .all(|v| v.is_empty())
    }
}

/// The renderer's options, every name looked up in the model.
pub fn parsed(ir: &ModelIr, o: &RenderOptions, sequence: Option<usize>) -> Result<Options> {
    let quad = ["quad".to_owned()];
    // A path is read off exact views, where nothing is foreshortened twice.
    let path = !o.motion.trails.is_empty() && o.motion.strip.is_none();
    let views = match (o.ruler || path) && o.views.is_empty() && o.grid <= 1 {
        true => &quad[..],
        false => &o.views,
    };
    Ok(Options {
        size: o.size,
        yaw: o.yaw,
        pitch: o.pitch,
        pick: pick::pick(ir, &o.bodygroups, o.skin, o.lod)?,
        sequence,
        frame: o.frame,
        background: o
            .background
            .map_or(Background::Transparent, Background::Solid),
        grid: o.grid,
        views: mark::views(views)?,
        focus: o.focus.as_deref().map(mark::parse).transpose()?,
        span: o.span,
        slice: o.slice,
        plain: o.plain,
        show: mark::kinds(&o.show)?,
        marks: mark::list(&o.marks)?,
        ruler: o.ruler,
    })
}

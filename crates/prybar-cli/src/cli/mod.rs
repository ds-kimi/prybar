//! Argument definitions. Help text is written for agents too: every flag
//! says what it expects and what comes back.

mod animate;
mod deps;
mod export;
mod import;
mod model;
mod package;
mod scene;
mod skin;
mod texture;
mod tools;
mod workshop;

pub use animate::{
    AnimateArgs, AnimateBeatsArgs, AnimateBonesArgs, AnimateCheckArgs, AnimateCommand,
    AnimateGenerateArgs, AnimateMakeArgs, AnimatePreviewArgs, AnimateRigArgs, AnimateSetupArgs,
};
pub use deps::{BundleArgs, DepsArgs};
pub use export::{ExportArgs, FormatArg, UnitsArg};
pub use import::{ImportArgs, UpArg};
pub use model::{DecompileArgs, InspectArgs};
pub use package::{FindArgs, ListArgs, PackArgs, UnpackArgs};
pub use scene::{LookArgs, MeasureArgs, MotionArgs, RenderArgs};
pub use skin::{ModeArg, SkinApplyArgs, SkinArgs, SkinCommand};
pub use texture::{FormatChoiceArg, TextureArgs};
pub use tools::{CompileArgs, GamesArgs, PublishArgs, VersionArgs, ViewArgs};
pub use workshop::{DownloadArgs, PrivacyArgs, WorkshopArgs, WorkshopCommand};

use clap::{Parser, Subcommand};

const EXIT_CODES: &str = "\
Exit codes:
  0  success
  1  internal error
  2  usage error (bad arguments, unknown game, missing tool path)
  3  input not found
  4  invalid input (malformed model, package or Workshop item)
  5  I/O error
  6  external tool failed (studiomdl, hlmv, Steam)
  7  batch partly failed (see the report's failures)";

/// Decompile Source engine models (MDL 04-53) and list, unpack or pack
/// VPK, GMA, APK and HFS packages. Built for scripts and AI agents.
#[derive(Debug, Parser)]
#[command(name = "prybar", version, after_help = EXIT_CODES)]
pub struct Cli {
    /// Print one machine-readable JSON document on stdout.
    #[arg(long, global = true)]
    pub json: bool,
    /// No progress and no human output (errors still go to stderr).
    #[arg(long, short, global = true)]
    pub quiet: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Summarize a model: version, bones, meshes, materials, sequences.
    Inspect(InspectArgs),
    /// Decompile models to QC, SMD, VTA and VRD.
    Decompile(DecompileArgs),
    /// Export models to glTF (.glb) with skeleton, textures, skins, animations and flexes.
    Export(ExportArgs),
    /// Turn a glTF or .blend made or edited in Blender into a studiomdl
    /// project (QC, SMD, VTA, VMT, VTF), and compile it with `--compile`.
    Import(ImportArgs),
    /// Render one model to a PNG without a GPU or window, or a sequence over time (`--strip`, `--trail`, `--gif`); missing materials show as a pink/black checker and are listed.
    Render(Box<RenderArgs>),
    /// Give positions as numbers: attachments, bones, any point, what is at a spot of a view, round openings such as muzzles.
    Measure(MeasureArgs),
    /// Make an animation for a model from a short JSON spec: keys, parts
    /// that follow others, events, activity.
    Animate(AnimateArgs),
    /// List every file a model needs (materials, textures, included models, companions, sounds) and where each was found or that it is missing.
    Deps(DepsArgs),
    /// Copy a model and everything it needs into a folder, or pack it into a .gma or .vpk.
    Bundle(BundleArgs),
    /// Find files by name in everything a game can load: its folders,
    /// VPKs, addons and Workshop items. Model refs go straight into `inspect`,
    /// `render`, `decompile` and the other model commands.
    Find(FindArgs),
    /// List the files in a VPK, GMA, APK or HFS package.
    List(ListArgs),
    /// Extract every file of a package.
    Unpack(UnpackArgs),
    /// Build a VPK or GMA from a folder.
    Pack(PackArgs),
    /// Compile a QC with the game's studiomdl.
    Compile(CompileArgs),
    /// Open a model in the game's hlmv.
    View(ViewArgs),
    /// Create or update a Steam Workshop item, or list yours.
    Publish(PublishArgs),
    /// Workshop helpers: your items, one item's stats and history,
    /// preview image and BBCode description checks, and downloading
    /// items or collections.
    Workshop(WorkshopArgs),
    /// Convert textures both ways: VTF to PNG (a file, or a model's
    /// material), image to VTF, or change a VTF's flags; `--info` reads its header.
    Texture(TextureArgs),
    /// Reskin a model: list its skin families and textures, extract them
    /// as PNG, check your edits, build them into VTF and VMT files.
    Skin(SkinArgs),
    /// Read or change the desktop app's analytics choice and its log of
    /// sent data. The CLI and MCP server never send anything.
    Privacy(PrivacyArgs),
    /// Show configured games; detect Steam installs.
    Games(GamesArgs),
    /// Print the version; `--check` asks GitHub for the latest release.
    Version(VersionArgs),
    /// Download, verify and install the latest release (or print the
    /// package-manager command when prybar is managed by one).
    SelfUpdate,
}

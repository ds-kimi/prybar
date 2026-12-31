//! Tool arguments. Field docs become the JSON schema descriptions the
//! agent reads, so they say what to pass, not how it is used inside.

mod animate;
mod config;
mod deps;
mod external;
mod import;
mod model;
mod package;
mod scene;
mod skin;
mod texture;
mod workshop;

pub use animate::{
    AnimateArgs, DescribeArgs, GenerateArgs, OtherArgs, PreviewArgs as AnimatePreviewArgs, What,
};
pub use config::{ConfigSetArgs, GamesArgs};
pub use deps::{BundleArgs, DepsArgs};
pub use external::{CompileArgs, PublishArgs, ViewArgs};
pub use import::ImportArgs;
pub use model::{DecompileArgs, ExportArgs, InspectArgs};
pub use package::{FindArgs, ListArgs, PackArgs, UnpackArgs};
pub use scene::{LookArgs, MeasureArgs, MotionArgs, RenderArgs};
pub use skin::{ApplySkinsArgs, EditSkinFileArgs, ExtractSkinsArgs, ListSkinsArgs, SkinStatusArgs};
pub use texture::{EncodeTextureArgs, TextureInfoArgs};
pub use workshop::{
    BbcodeArgs, DownloadArgs, GameArgs, ItemArgs, ItemsArgs, PreviewArgs, PrivacyArgs, TextureArgs,
};

fn yes() -> bool {
    true
}

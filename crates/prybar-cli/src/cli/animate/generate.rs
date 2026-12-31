use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct AnimateGenerateArgs {
    /// What a person does, in plain English: "a person waves with the
    /// right hand". Not sent anywhere unless `--provider` names a service.
    pub prompt: String,
    /// Who makes them: `local` (SprongMotion) and `kimodo` (a kimodo.cpp
    /// you built, named in the config) on this machine; `uthana` and `meshy`
    /// are services for your own key in UTHANA_API_KEY or MESHY_API_KEY.
    #[arg(long, default_value = "local", value_parser = ["local", "kimodo", "uthana", "meshy"])]
    pub provider: String,
    /// Send the prompt to the service and pay for it. Without this you are
    /// told what would be sent and the price.
    #[arg(long)]
    pub yes: bool,
    /// Length: 0.5 to 10 seconds, 4 to 10 for uthana, 2 to 10 for meshy;
    /// 3 by default, 4 for uthana.
    #[arg(long)]
    pub seconds: Option<f64>,
    /// How many clips to make (1 to 16); each seed gives another one. 4 by
    /// default, 1 with another provider than `local`.
    #[arg(long)]
    pub seeds: Option<u32>,
    /// The first seed. The same seed and prompt give the same
    /// clip, but not from a service.
    #[arg(long, default_value_t = 1)]
    pub seed: u32,
    /// Places to pass on the ground, `left,forward` in metres, twice or
    /// more: `--path 0,0 --path 0,2 --path 1,3`.
    #[arg(long = "path", value_name = "LEFT,FORWARD", allow_hyphen_values = true, value_parser = place)]
    pub path: Vec<[f64; 2]>,
    /// Model to put them on (.mdl or `package:path.mdl`), to check, draw and
    /// sort them.
    #[arg(long)]
    pub like: Option<String>,
    /// Output folder, created if missing.
    #[arg(long, short)]
    pub out: PathBuf,
    /// Name of the sequence and the files; from the prompt by default.
    #[arg(long)]
    pub name: Option<String>,
    /// Replace files of the same names.
    #[arg(long)]
    pub overwrite: bool,
}

#[derive(Debug, Args)]
pub struct AnimateSetupArgs {
    /// Download the motion model, after its checksum is right.
    #[arg(long)]
    pub yes: bool,
}

fn place(s: &str) -> Result<[f64; 2], String> {
    let (left, forward) = s.split_once(',').ok_or("expected left,forward")?;
    let number = |v: &str| v.trim().parse().map_err(|_| format!("`{v}` is no number"));
    Ok([number(left)?, number(forward)?])
}

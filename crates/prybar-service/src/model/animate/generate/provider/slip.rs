use super::super::GeneratedClip;
use super::Provider;
use crate::{Result, ServiceError};
use prybar_tools::motion::{Ask, Made, Provider as Maker};
use prybar_tools::ToolError;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

/// A note beside a clip that was ordered from a service and is not there
/// yet. Whoever gives up waiting and asks again would pay twice.
pub struct Slip(Option<PathBuf>);

impl Slip {
    /// Before the order. An old note stops it.
    fn open(provider: Provider, clip: &GeneratedClip) -> Result<Self> {
        if matches!(provider, Provider::Local | Provider::Kimodo) {
            return Ok(Slip(None));
        }
        let at = clip.bvh.with_extension("ordered.txt");
        let new = std::fs::File::create_new(&at);
        match new.and_then(|mut f| f.write_all(b"ordered, no answer yet\n")) {
            Ok(()) => Ok(Slip(Some(at))),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                let said = std::fs::read_to_string(&at).unwrap_or_default();
                let (at, said) = (at.display(), said.trim());
                Err(ServiceError::Usage(format!(
                    "{at} exists ({said}): this clip was ordered before, and may still come or be paid. Nothing was ordered now. Look at the service's site; delete the file to order again"
                )))
            }
            Err(e) => Err(ServiceError::io(&at, e)),
        }
    }

    /// The latest word on it, which names the job.
    fn note(&self, said: &str) {
        if let Some(at) = &self.0 {
            // The order goes on without: the file itself is what counts.
            let _ = std::fs::write(at, format!("{said}\n"));
        }
    }

    /// The clip is here, or was never ordered.
    pub fn close(self) {
        if let Some(at) = self.0 {
            let _ = std::fs::remove_file(at);
        }
    }
}

/// Has the clip made. The slip is to be closed once it is on the disk.
pub fn order(
    (provider, maker): (Provider, &dyn Maker),
    ask: &Ask,
    clip: &GeneratedClip,
    progress: &dyn Fn(&str),
) -> Result<(Made, Slip)> {
    let slip = Slip::open(provider, clip)?;
    let made = maker.make(ask, &|m| {
        slip.note(m);
        progress(m);
    });
    match made {
        Ok(made) => Ok((made, slip)),
        Err(ToolError::Ordered(why)) => {
            slip.note(&why);
            Err(crate::tools::tool_error(ToolError::Ordered(why)))
        }
        Err(e) => {
            slip.close();
            Err(crate::tools::tool_error(e))
        }
    }
}

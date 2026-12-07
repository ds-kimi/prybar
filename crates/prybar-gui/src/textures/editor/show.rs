//! What the preview decodes for a lone texture, and the edits that
//! change it.

use std::sync::Arc;

use super::{Editor, Output, Side, Source};
use crate::textures::pixels::{self, Channels};
use crate::textures::view::Work;

/// The picture on one side: the file as opened, or the encoded result.
#[derive(Clone)]
pub enum Picture {
    Source(Arc<Source>),
    Output(Arc<Output>),
}

impl Picture {
    /// Mip `mip` as RGBA; an image file has only its full size.
    pub fn decode(&self, mip: u8) -> Result<prybar_vtf::Image, String> {
        let vtf = match self {
            Picture::Source(s) => s.vtf.as_ref(),
            Picture::Output(o) => Some(&o.vtf),
        };
        match (vtf, self) {
            (Some(v), _) => v.decode(mip).map_err(|e| e.to_string()),
            (None, Picture::Source(s)) => Ok(s.image.clone()),
            (None, Picture::Output(_)) => Err("no encoded texture".into()),
        }
    }
}

impl Editor {
    /// The side on screen, when it has something to show.
    pub fn picture(&self) -> Option<Picture> {
        match self.side {
            Side::Source => self.source.clone().map(Picture::Source),
            Side::Compressed => self.output().cloned().map(Picture::Output),
        }
    }

    /// Mip levels of the side on screen.
    pub fn mips(&self) -> u8 {
        let vtf = match self.picture() {
            Some(Picture::Source(s)) => s.vtf.as_ref().map(|v| v.header.mips),
            Some(Picture::Output(o)) => Some(o.vtf.header.mips),
            None => None,
        };
        vtf.unwrap_or(1).max(1)
    }

    pub fn work(&self, mip: u8, ch: Channels) -> Option<Work> {
        let p = self.picture()?;
        Some(Box::new(move || pixels::shown(p.decode(mip)?, ch)))
    }
}

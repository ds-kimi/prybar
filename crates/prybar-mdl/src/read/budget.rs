use super::Source;
use crate::{Error, Result};

impl Source<'_> {
    pub fn charge(&self, cost: usize) -> Result<()> {
        let left = self.budget.get().checked_sub(cost).ok_or(Error::Invalid {
            what: "parse budget exceeded by",
            value: cost as i64,
        })?;
        self.budget.set(left);
        Ok(())
    }

    /// Charges decoded bone-frames, which have a budget of their own.
    pub fn charge_poses(&self, bone_frames: usize) -> Result<()> {
        let left = self.poses.get().checked_sub(bone_frames);
        self.poses.set(left.ok_or(Error::Invalid {
            what: "decoded bone-frames",
            value: bone_frames as i64,
        })?);
        Ok(())
    }
}

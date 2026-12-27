//! Whether the GPU went away under us.

use std::sync::atomic::Ordering;

use super::Gpu;

impl Gpu {
    /// The loss is only told on a poll, which a failed frame may not
    /// have reached.
    pub fn is_lost(&self) -> bool {
        let _ = self.device.poll(wgpu::PollType::Poll);
        self.lost.load(Ordering::Relaxed)
    }
}

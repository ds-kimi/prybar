use std::sync::atomic::AtomicBool;

use super::{Fetch, FetchEvent, WorkshopNode};
use crate::backend::off::Off;
use crate::WorkshopError;

impl Fetch for Off {
    fn query(&self, _app_id: u32, _ids: &[u64]) -> Result<Vec<WorkshopNode>, WorkshopError> {
        Err(WorkshopError::Disabled)
    }

    fn download(
        &self,
        _app_id: u32,
        _nodes: &[WorkshopNode],
        _force: bool,
        _on_event: &mut dyn FnMut(FetchEvent),
        _cancel: &AtomicBool,
    ) -> Result<(), WorkshopError> {
        Err(WorkshopError::Disabled)
    }
}

use std::sync::atomic::AtomicBool;

mod batch;
mod download;
mod query;
mod stall;

use super::SteamClient;
use crate::backend::fetch::{Fetch, FetchEvent, WorkshopNode};
use crate::WorkshopError;

impl Fetch for SteamClient {
    fn query(&self, app_id: u32, ids: &[u64]) -> Result<Vec<WorkshopNode>, WorkshopError> {
        query::query(app_id, ids)
    }

    fn download(
        &self,
        app_id: u32,
        nodes: &[WorkshopNode],
        force: bool,
        on_event: &mut dyn FnMut(FetchEvent),
        cancel: &AtomicBool,
    ) -> Result<(), WorkshopError> {
        download::download(app_id, nodes, force, on_event, cancel)
    }
}

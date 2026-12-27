//! Wiring done once on a real launch; tests build the state by hand.

use gpui::Context;

use crate::state::AppState;

/// Real launch only: the store, the kill switches, the crash hook, then
/// the launch event.
pub fn launch(state: &mut AppState, cx: &mut Context<AppState>) {
    let p = &mut state.privacy;
    p.store = crate::telemetry::default_dir().map(prybar_telemetry::Store::new);
    p.endpoint = prybar_telemetry::ENDPOINT;
    p.blocked = prybar_telemetry::blocked();
    p.hook = prybar_telemetry::report::install;
    state.hook_crashes();
    state.start_telemetry(cx);
}

impl AppState {
    /// A crash is queued only where it could also be sent: not before the
    /// notice is answered, nor with a kill switch set.
    pub(super) fn hook_crashes(&mut self) {
        let p = &mut self.privacy;
        if let (false, true, Some(store)) = (p.hooked, p.sending(), p.store.clone()) {
            p.hooked = true;
            (p.hook)(store, crate::update::VERSION);
        }
    }

    pub(super) fn reload_sent_log(&mut self) {
        if let Some(store) = &self.privacy.store {
            self.privacy.log = store.entries();
        }
    }
}

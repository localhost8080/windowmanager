//! Focus policy, kept separate because it is where the races live.
//!
//! Races to handle here: focus requests that cross a window being destroyed,
//! EnterNotify events caused by our own restacking, and clients that map and
//! immediately ask for focus. Track the last request serial so stale events
//! can be ignored.

#[derive(Default)]
pub struct Focus {
    pub current: Option<u32>,
    pub pending: Option<u32>,
    /// Ignore EnterNotify events with a sequence number below this.
    pub ignore_enter_until: u16,
}

impl Focus {
    /// Record intent. The backend call happens in the manager.
    pub fn request(&mut self, window: Option<u32>) {
        self.pending = window;
    }

    pub fn confirm(&mut self, window: Option<u32>) {
        self.current = window;
        if self.pending == window {
            self.pending = None;
        }
    }

    /// Drop a destroyed window. Returns the id to focus next, if any.
    pub fn window_gone(&mut self, window: u32) -> Option<u32> {
        if self.current == Some(window) {
            self.current = None;
        }
        if self.pending == Some(window) {
            self.pending = None;
        }
        // TODO: pick the previously focused window on this workspace.
        None
    }

    pub fn should_follow_mouse(&self, sequence: u16) -> bool {
        sequence >= self.ignore_enter_until
    }
}

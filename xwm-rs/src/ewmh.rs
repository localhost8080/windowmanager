//! EWMH: the hints that let pagers, panels and apps talk to the window manager.

use std::collections::HashMap;

use crate::protocol::Connection;

pub const SUPPORTED: [&str; 11] = [
    "_NET_SUPPORTED",
    "_NET_CLIENT_LIST",
    "_NET_NUMBER_OF_DESKTOPS",
    "_NET_CURRENT_DESKTOP",
    "_NET_ACTIVE_WINDOW",
    "_NET_WM_NAME",
    "_NET_WM_STATE",
    "_NET_WM_STATE_FULLSCREEN",
    "_NET_WM_DESKTOP",
    "_NET_CLOSE_WINDOW",
    "_NET_SUPPORTING_WM_CHECK",
];

pub struct Ewmh {
    pub atoms: HashMap<&'static str, u32>,
}

impl Ewmh {
    pub fn new() -> Self {
        Ewmh { atoms: HashMap::new() }
    }

    /// Intern atoms, create the check window, set _NET_SUPPORTED on the root.
    pub fn advertise_support(&mut self, _conn: &mut Connection) {
        // TODO: intern every name in SUPPORTED, then ChangeProperty on the root.
    }

    pub fn set_client_list(&self, _windows: &[u32]) {
        // TODO: _NET_CLIENT_LIST on the root, in mapping order.
    }

    pub fn set_current_desktop(&self, _index: usize) {
        // TODO: _NET_CURRENT_DESKTOP on the root.
    }

    pub fn set_active_window(&self, _window: Option<u32>) {
        // TODO: _NET_ACTIVE_WINDOW on the root, None means no window.
    }

    /// React to requests such as _NET_ACTIVE_WINDOW and _NET_CLOSE_WINDOW.
    pub fn handle_client_message(&self, _window: u32, _name: &str, _data: [u32; 5]) {
        // TODO: dispatch on name and call back into the manager.
    }
}

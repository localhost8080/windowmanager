//! ICCCM: the older contract between a client and its window manager.

use crate::protocol::Connection;

/// WM_STATE values written onto managed windows.
pub const WITHDRAWN: u32 = 0;
pub const NORMAL: u32 = 1;
pub const ICONIC: u32 = 3;

#[derive(Default)]
pub struct SizeHints {
    pub min_size: Option<(u32, u32)>,
    pub max_size: Option<(u32, u32)>,
    pub increments: Option<(u32, u32)>,
    pub base_size: Option<(u32, u32)>,
}

pub struct WmHints {
    /// The input field of WM_HINTS. False means use WM_TAKE_FOCUS.
    pub accepts_input: bool,
    pub urgent: bool,
    pub initial_iconic: bool,
}

pub struct Icccm;

impl Icccm {
    pub fn new() -> Self {
        Icccm
    }

    pub fn read_normal_hints(&self, _window: u32) -> SizeHints {
        // TODO: GetProperty WM_NORMAL_HINTS and decode the flags.
        SizeHints::default()
    }

    pub fn read_wm_hints(&self, _window: u32) -> WmHints {
        // TODO: GetProperty WM_HINTS.
        WmHints { accepts_input: true, urgent: false, initial_iconic: false }
    }

    pub fn supports_delete(&self, _window: u32) -> bool {
        // TODO: look for WM_DELETE_WINDOW in WM_PROTOCOLS.
        true
    }

    pub fn send_delete(&self, _conn: &mut Connection, _window: u32) {
        // TODO: SendEvent a WM_PROTOCOLS ClientMessage carrying WM_DELETE_WINDOW.
    }

    pub fn set_wm_state(&self, _window: u32, _state: u32) {
        // TODO: ChangeProperty WM_STATE.
    }

    /// Tell a client its real geometry after we ignore or alter its request.
    pub fn synthetic_configure_notify(&self, _window: u32, _x: i32, _y: i32, _w: u32, _h: u32) {
        // TODO: SendEvent ConfigureNotify, required by ICCCM section 4.1.5.
    }
}

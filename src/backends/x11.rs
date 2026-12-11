//! X11 backend built on the raw protocol in `protocol`.

use super::{Backend, BackendEvent, Error, EventKind, Geometry};
use crate::ewmh::Ewmh;
use crate::icccm::Icccm;
use crate::protocol::{self, Connection};

pub struct X11Backend {
    conn: Connection,
    ewmh: Ewmh,
    icccm: Icccm,
}

impl X11Backend {
    pub fn new(display: &str) -> Self {
        X11Backend { conn: Connection::new(display), ewmh: Ewmh::new(), icccm: Icccm::new() }
    }

    fn translate(code: u8, sequence: u16) -> Option<BackendEvent> {
        let kind = match code {
            protocol::MAP_REQUEST => EventKind::Map,
            protocol::UNMAP_NOTIFY => EventKind::Unmap,
            protocol::DESTROY_NOTIFY => EventKind::Destroy,
            protocol::CONFIGURE_REQUEST => EventKind::Configure,
            protocol::KEY_PRESS => EventKind::Key,
            protocol::PROPERTY_NOTIFY => EventKind::Property,
            protocol::CLIENT_MESSAGE => EventKind::Message,
            protocol::ENTER_NOTIFY => EventKind::Enter,
            _ => return None,
        };
        // TODO: unpack the window id and fields for each event layout.
        Some(BackendEvent { kind, window: 0, sequence })
    }
}

impl Backend for X11Backend {
    fn name(&self) -> &'static str {
        "x11"
    }

    fn connect(&mut self) -> Result<(), Error> {
        self.conn.connect()?;
        // Becoming the window manager means selecting SubstructureRedirect on
        // the root. Only one client may hold it; a second attempt gets BadAccess.
        // TODO: ChangeWindowAttributes(root, event_mask=SubstructureRedirect|...)
        self.ewmh.advertise_support(&mut self.conn);
        Ok(())
    }

    fn next_event(&mut self) -> Result<BackendEvent, Error> {
        loop {
            let raw = self.conn.next_event()?;
            if let Some(event) = Self::translate(raw.code, raw.sequence) {
                return Ok(event);
            }
        }
    }

    fn screen_geometry(&self) -> Geometry {
        todo!("from the setup reply, or RandR later")
    }

    fn move_resize(&mut self, _window: u32, _geometry: Geometry) {
        todo!("ConfigureWindow with x, y, width, height")
    }

    fn map(&mut self, _window: u32) {
        todo!("MapWindow")
    }

    fn unmap(&mut self, _window: u32) {
        todo!("UnmapWindow, ignoring our own UnmapNotify")
    }

    fn focus(&mut self, _window: u32) {
        todo!("SetInputFocus, respect WM_HINTS input")
    }

    fn close(&mut self, window: u32) {
        if self.icccm.supports_delete(window) {
            self.icccm.send_delete(&mut self.conn, window);
        } else {
            todo!("KillClient")
        }
    }

    fn raise_window(&mut self, _window: u32) {
        todo!("ConfigureWindow stack_mode=Above")
    }
}

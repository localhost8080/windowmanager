//! Wayland backend (idea, not started).
//!
//! A compositor that talks wl_compositor and xdg_shell directly, so Wayland
//! windows land in the same layouts and workspaces as X11 ones. XWayland can
//! cover the legacy side. See the README feature list.

use super::{Backend, BackendEvent, Error, Geometry};

pub struct WaylandBackend;

impl Backend for WaylandBackend {
    fn name(&self) -> &'static str {
        "wayland"
    }
    fn connect(&mut self) -> Result<(), Error> {
        todo!()
    }
    fn next_event(&mut self) -> Result<BackendEvent, Error> {
        todo!()
    }
    fn screen_geometry(&self) -> Geometry {
        todo!()
    }
    fn move_resize(&mut self, _window: u32, _geometry: Geometry) {
        todo!()
    }
    fn map(&mut self, _window: u32) {
        todo!()
    }
    fn unmap(&mut self, _window: u32) {
        todo!()
    }
    fn focus(&mut self, _window: u32) {
        todo!()
    }
    fn close(&mut self, _window: u32) {
        todo!()
    }
    fn raise_window(&mut self, _window: u32) {
        todo!()
    }
}

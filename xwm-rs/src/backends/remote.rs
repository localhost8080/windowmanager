//! Remote window sources (idea, not started).
//!
//! Each remote session shows up as one or more windows in the local layouts:
//!   * VNC: a framebuffer window per remote desktop (RFB protocol)
//!   * SSH: tunnel an X11 or Wayland display from another machine
//!   * RDP and other remote desktop protocols later

use super::{Backend, BackendEvent, Error, Geometry};

#[derive(Clone, Debug)]
pub enum RemoteKind {
    Vnc,
    SshX11,
    SshWayland,
}

#[derive(Clone, Debug)]
pub struct RemoteTarget {
    pub host: String,
    pub kind: RemoteKind,
    pub port: Option<u16>,
    pub user: Option<String>,
}

/// Placeholder: spawn `ssh -X` style forwarding or an RFB client, then wrap the display.
pub struct RemoteBackend {
    pub target: RemoteTarget,
}

impl Backend for RemoteBackend {
    fn name(&self) -> &'static str {
        "remote"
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

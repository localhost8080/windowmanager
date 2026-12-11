//! Display system backends. One window manager, many window sources.
//!
//! The manager only talks to the `Backend` trait, so X11, Wayland and remote
//! desktops can all feed windows into the same layouts and workspaces.

pub mod remote;
pub mod wayland;
pub mod x11;

pub type Error = Box<dyn std::error::Error>;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    Map,
    Unmap,
    Destroy,
    Configure,
    Key,
    Property,
    Message,
    Enter,
}

impl EventKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EventKind::Map => "map",
            EventKind::Unmap => "unmap",
            EventKind::Destroy => "destroy",
            EventKind::Configure => "configure",
            EventKind::Key => "key",
            EventKind::Property => "property",
            EventKind::Message => "message",
            EventKind::Enter => "enter",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BackendEvent {
    pub kind: EventKind,
    pub window: u32,
    pub sequence: u16,
}

pub trait Backend {
    fn name(&self) -> &'static str;
    /// Open the connection and claim the window manager role.
    fn connect(&mut self) -> Result<(), Error>;
    /// Block for the next event, in server order.
    fn next_event(&mut self) -> Result<BackendEvent, Error>;
    fn screen_geometry(&self) -> Geometry;
    fn move_resize(&mut self, window: u32, geometry: Geometry);
    fn map(&mut self, window: u32);
    fn unmap(&mut self, window: u32);
    fn focus(&mut self, window: u32);
    /// Ask the client to close politely, kill it only as a fallback.
    fn close(&mut self, window: u32);
    fn raise_window(&mut self, window: u32);
}

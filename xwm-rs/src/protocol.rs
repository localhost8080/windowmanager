//! Raw X11 wire protocol over a socket. No Xlib, no xcb.
//!
//! Only the framing and a few request encoders live here. Everything is a
//! stub to be filled in against the X Window System Protocol spec.

use std::io::Write;
use std::os::unix::net::UnixStream;

// Core request opcodes used by a window manager.
pub const CHANGE_WINDOW_ATTRIBUTES: u8 = 2;
pub const MAP_WINDOW: u8 = 8;
pub const CONFIGURE_WINDOW: u8 = 12;
pub const INTERN_ATOM: u8 = 16;
pub const CHANGE_PROPERTY: u8 = 18;
pub const GET_PROPERTY: u8 = 20;
pub const SEND_EVENT: u8 = 25;
pub const SET_INPUT_FOCUS: u8 = 42;
pub const KILL_CLIENT: u8 = 113;

// Core event codes.
pub const KEY_PRESS: u8 = 2;
pub const ENTER_NOTIFY: u8 = 7;
pub const DESTROY_NOTIFY: u8 = 17;
pub const UNMAP_NOTIFY: u8 = 18;
pub const MAP_REQUEST: u8 = 20;
pub const CONFIGURE_REQUEST: u8 = 23;
pub const PROPERTY_NOTIFY: u8 = 28;
pub const CLIENT_MESSAGE: u8 = 33;

/// Every core event is exactly 32 bytes.
pub const EVENT_SIZE: usize = 32;

pub struct Event {
    pub code: u8,
    pub sequence: u16,
    pub raw: [u8; EVENT_SIZE], // decoded by the caller
}

#[derive(Debug)]
pub enum ProtocolError {
    Io(std::io::Error),
    Setup(String),
    X11 { code: u8, sequence: u16 },
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ProtocolError {}

impl From<std::io::Error> for ProtocolError {
    fn from(e: std::io::Error) -> Self {
        ProtocolError::Io(e)
    }
}

/// One socket to the X server: handshake, send requests, read events.
pub struct Connection {
    display: String,
    stream: Option<UnixStream>,
    pub sequence: u16,
    pub root: u32,
    pub resource_base: u32,
}

impl Connection {
    pub fn new(display: &str) -> Self {
        Connection { display: display.into(), stream: None, sequence: 0, root: 0, resource_base: 0 }
    }

    pub fn connect(&mut self) -> Result<(), ProtocolError> {
        let number = self.display.rsplit(':').next().unwrap_or("0").split('.').next().unwrap_or("0");
        self.stream = Some(UnixStream::connect(format!("/tmp/.X11-unix/X{number}"))?);
        self.handshake()
    }

    fn handshake(&mut self) -> Result<(), ProtocolError> {
        let (name, data) = self.read_xauthority();
        let mut out = vec![b'l', 0];
        for v in [11u16, 0, name.len() as u16, data.len() as u16, 0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend(pad(name));
        out.extend(pad(data));
        self.send(&out)?;
        // TODO: parse the setup reply: root window, resource id base and mask,
        // screen size, pixmap formats. Fail with ProtocolError::Setup on status != 1.
        Ok(())
    }

    fn read_xauthority(&self) -> (Vec<u8>, Vec<u8>) {
        // TODO: parse $XAUTHORITY (or ~/.Xauthority) and return the entry for this display.
        (Vec::new(), Vec::new())
    }

    /// Encode and send one request. Returns its sequence number.
    pub fn request(&mut self, opcode: u8, body: &[u8], data: u8) -> Result<u16, ProtocolError> {
        let length = ((4 + body.len() + 3) / 4) as u16;
        let mut out = vec![opcode, data];
        out.extend_from_slice(&length.to_le_bytes());
        out.extend(pad(body.to_vec()));
        self.send(&out)?;
        self.sequence = self.sequence.wrapping_add(1);
        Ok(self.sequence)
    }

    /// Block until the next event. Replies and errors are routed elsewhere.
    pub fn next_event(&mut self) -> Result<Event, ProtocolError> {
        // TODO: read 32 bytes, route replies (code 1) by sequence number and
        // errors (code 0) to the pending request, return real events.
        todo!("read and route one server message")
    }

    pub fn intern_atom(&mut self, name: &str) -> Result<u32, ProtocolError> {
        let mut body = (name.len() as u16).to_le_bytes().to_vec();
        body.extend([0, 0]);
        body.extend(name.as_bytes());
        let _seq = self.request(INTERN_ATOM, &body, 0)?;
        todo!("wait for the reply with this sequence number")
    }

    fn send(&mut self, payload: &[u8]) -> Result<(), ProtocolError> {
        match self.stream.as_mut() {
            Some(s) => Ok(s.write_all(payload)?),
            None => Err(ProtocolError::Setup("not connected".into())),
        }
    }
}

fn pad(mut data: Vec<u8>) -> Vec<u8> {
    while data.len() % 4 != 0 {
        data.push(0);
    }
    data
}

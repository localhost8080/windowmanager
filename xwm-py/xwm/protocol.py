"""Raw X11 wire protocol over a socket. No Xlib, no xcb.

Only the framing and a few request encoders live here. Everything is a
stub to be filled in against the X Window System Protocol spec.
"""

import os
import socket
import struct
from dataclasses import dataclass

# Core request opcodes used by a window manager.
CREATE_WINDOW = 1
CHANGE_WINDOW_ATTRIBUTES = 2
GET_WINDOW_ATTRIBUTES = 3
MAP_WINDOW = 8
CONFIGURE_WINDOW = 12
GET_GEOMETRY = 14
QUERY_TREE = 15
INTERN_ATOM = 16
CHANGE_PROPERTY = 18
GET_PROPERTY = 20
SEND_EVENT = 25
GRAB_KEY = 33
SET_INPUT_FOCUS = 42
KILL_CLIENT = 113

# Core event codes.
KEY_PRESS = 2
ENTER_NOTIFY = 7
DESTROY_NOTIFY = 17
UNMAP_NOTIFY = 18
MAP_REQUEST = 20
CONFIGURE_REQUEST = 23
PROPERTY_NOTIFY = 28
CLIENT_MESSAGE = 33

EVENT_SIZE = 32  # every core event is exactly 32 bytes


@dataclass
class Event:
    code: int
    sequence: int
    raw: bytes  # the full 32 byte block, decoded by the caller


class ProtocolError(Exception):
    """Raised for X errors and malformed server data."""


class Connection:
    """One socket to the X server: handshake, send requests, read events."""

    def __init__(self, display: str) -> None:
        self.display = display
        self.sock: socket.socket | None = None
        self.sequence = 0
        self.root = 0
        self.resource_base = 0

    def connect(self) -> None:
        number = self.display.split(":")[-1].split(".")[0]
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(f"/tmp/.X11-unix/X{number}")
        self._handshake()

    def _handshake(self) -> None:
        name, data = self._read_xauthority()
        header = struct.pack("<BxHHHHxx", ord("l"), 11, 0, len(name), len(data))
        self._send(header + _pad(name) + _pad(data))
        # TODO: parse the setup reply: root window, resource id base and mask,
        # screen size, pixmap formats. Fail with ProtocolError on status != 1.

    def _read_xauthority(self) -> tuple[bytes, bytes]:
        path = os.environ.get("XAUTHORITY", os.path.expanduser("~/.Xauthority"))
        # TODO: parse the Xauthority file and return the entry for this display.
        return b"", b""

    def request(self, opcode: int, body: bytes = b"", data: int = 0) -> int:
        """Encode and send one request. Returns its sequence number."""
        length = (4 + len(body) + 3) // 4
        self._send(struct.pack("<BBH", opcode, data, length) + _pad(body))
        self.sequence = (self.sequence + 1) & 0xFFFF
        return self.sequence

    def next_event(self) -> Event:
        """Block until the next event. Replies and errors are routed elsewhere."""
        # TODO: read 32 bytes, route replies (code 1) by sequence number and
        # errors (code 0) to the pending request, return real events.
        raise NotImplementedError

    def intern_atom(self, name: str) -> int:
        body = struct.pack("<H2x", len(name)) + name.encode()
        self.request(INTERN_ATOM, body, data=0)
        raise NotImplementedError  # TODO: wait for the reply with this sequence

    def _send(self, payload: bytes) -> None:
        assert self.sock is not None
        self.sock.sendall(payload)


def _pad(data: bytes) -> bytes:
    return data + b"\0" * (-len(data) % 4)

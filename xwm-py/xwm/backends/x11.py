"""X11 backend built on the raw protocol in xwm.protocol."""

import logging
from typing import Iterator

from .. import protocol
from ..ewmh import Ewmh
from ..icccm import Icccm
from .base import Backend, BackendEvent, Geometry

log = logging.getLogger(__name__)


class X11Backend(Backend):
    name = "x11"

    def __init__(self, display: str) -> None:
        self.conn = protocol.Connection(display)
        self.ewmh = Ewmh(self.conn)
        self.icccm = Icccm(self.conn)

    def connect(self) -> None:
        self.conn.connect()
        # Becoming the window manager means selecting SubstructureRedirect on
        # the root. Only one client may hold it; a second attempt gets BadAccess.
        # TODO: ChangeWindowAttributes(root, event_mask=SubstructureRedirect|...)
        self.ewmh.advertise_support()

    def events(self) -> Iterator[BackendEvent]:
        while True:
            raw = self.conn.next_event()
            event = self._translate(raw)
            if event is not None:
                yield event

    def _translate(self, raw: protocol.Event) -> BackendEvent | None:
        kinds = {
            protocol.MAP_REQUEST: "map",
            protocol.UNMAP_NOTIFY: "unmap",
            protocol.DESTROY_NOTIFY: "destroy",
            protocol.CONFIGURE_REQUEST: "configure",
            protocol.KEY_PRESS: "key",
            protocol.PROPERTY_NOTIFY: "property",
            protocol.CLIENT_MESSAGE: "message",
            protocol.ENTER_NOTIFY: "enter",
        }
        kind = kinds.get(raw.code)
        if kind is None:
            return None
        # TODO: unpack the window id and fields for each event layout.
        return BackendEvent(kind=kind, window=0, data={"sequence": raw.sequence})

    def screen_geometry(self) -> Geometry:
        raise NotImplementedError  # TODO: from the setup reply, or RandR later

    def move_resize(self, window: int, geometry: Geometry) -> None:
        raise NotImplementedError  # TODO: ConfigureWindow with x, y, width, height

    def map(self, window: int) -> None:
        raise NotImplementedError  # TODO: MapWindow

    def unmap(self, window: int) -> None:
        raise NotImplementedError  # TODO: UnmapWindow, ignoring our own UnmapNotify

    def focus(self, window: int) -> None:
        raise NotImplementedError  # TODO: SetInputFocus, respect WM_HINTS input

    def close(self, window: int) -> None:
        if self.icccm.supports_delete(window):
            self.icccm.send_delete(window)
        else:
            raise NotImplementedError  # TODO: KillClient

    def raise_window(self, window: int) -> None:
        raise NotImplementedError  # TODO: ConfigureWindow stack_mode=Above

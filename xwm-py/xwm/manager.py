"""The window manager: owns the state and reacts to backend events."""

import logging

from .backends.base import Backend, BackendEvent, Geometry
from .ewmh import Ewmh
from .focus import Focus
from .layouts import LAYOUTS, Layout
from .metrics import Metrics
from .workspaces import Workspaces

log = logging.getLogger(__name__)


class WindowManager:
    def __init__(self, backends: list[Backend], layout: str = "tiling", workspaces: int = 9) -> None:
        self.backends = backends
        self.layout: Layout = LAYOUTS[layout]()
        self.workspaces = Workspaces(workspaces)
        self.focus = Focus()
        self.metrics = Metrics()
        self.owner: dict[int, Backend] = {}  # window id -> backend that owns it

    def run(self) -> None:
        for backend in self.backends:
            backend.connect()
        # TODO: one thread or selector per backend; a single loop is enough for now.
        for event in self.backends[0].events():
            started = self.metrics.start()
            self.dispatch(self.backends[0], event)
            self.metrics.record(event.kind, started)

    def dispatch(self, backend: Backend, event: BackendEvent) -> None:
        handler = getattr(self, f"on_{event.kind}", None)
        if handler is None:
            log.debug("unhandled event %s", event.kind)
            return
        handler(backend, event)

    # --- events ---

    def on_map(self, backend: Backend, event: BackendEvent) -> None:
        """A client asked to be shown. Manage it, tile it, then map it."""
        self.owner[event.window] = backend
        self.workspaces.add(event.window)
        self.relayout()
        backend.map(event.window)
        self.set_focus(event.window)

    def on_unmap(self, backend: Backend, event: BackendEvent) -> None:
        self.forget(event.window)

    def on_destroy(self, backend: Backend, event: BackendEvent) -> None:
        self.forget(event.window)

    def on_configure(self, backend: Backend, event: BackendEvent) -> None:
        # Tiled windows ignore their own size requests but must still be told
        # their real geometry (ICCCM synthetic ConfigureNotify).
        self.relayout()

    def on_enter(self, backend: Backend, event: BackendEvent) -> None:
        if self.focus.should_follow_mouse(event.data.get("sequence", 0)):
            self.set_focus(event.window)

    def on_key(self, backend: Backend, event: BackendEvent) -> None:
        # TODO: key bindings: switch workspace, move window, close, change layout.
        pass

    def on_message(self, backend: Backend, event: BackendEvent) -> None:
        # TODO: route EWMH client messages to Ewmh.handle_client_message.
        pass

    def on_property(self, backend: Backend, event: BackendEvent) -> None:
        # TODO: re-read hints that changed (WM_HINTS urgency, titles, struts).
        pass

    # --- actions ---

    def set_focus(self, window: int | None) -> None:
        self.focus.request(window)
        if window is not None:
            self.owner[window].focus(window)
        self.focus.confirm(window)

    def forget(self, window: int) -> None:
        """Release every record of a window. Leaks here break the 100 window bar."""
        self.workspaces.remove(window)
        self.owner.pop(window, None)
        self.set_focus(self.focus.window_gone(window))
        self.relayout()

    def relayout(self) -> None:
        windows = self.workspaces.active.windows
        if not windows:
            return
        backend = self.owner[windows[0]]
        area = backend.screen_geometry()
        for window, geometry in self.layout.arrange(windows, area).items():
            self.owner[window].move_resize(window, geometry)

    def switch_workspace(self, index: int) -> None:
        old = list(self.workspaces.active.windows)
        if not self.workspaces.switch(index):
            return
        for window in old:
            self.owner[window].unmap(window)
        for window in self.workspaces.active.windows:
            self.owner[window].map(window)
        self.relayout()

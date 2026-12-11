"""Wayland backend (idea, not started).

A compositor that talks wl_compositor and xdg_shell directly, so Wayland
windows land in the same layouts and workspaces as X11 ones. XWayland can
cover the legacy side. See the README feature list.
"""

from typing import Iterator

from .base import Backend, BackendEvent, Geometry


class WaylandBackend(Backend):
    name = "wayland"

    def connect(self) -> None:
        raise NotImplementedError

    def events(self) -> Iterator[BackendEvent]:
        raise NotImplementedError

    def screen_geometry(self) -> Geometry:
        raise NotImplementedError

    def move_resize(self, window: int, geometry: Geometry) -> None:
        raise NotImplementedError

    def map(self, window: int) -> None:
        raise NotImplementedError

    def unmap(self, window: int) -> None:
        raise NotImplementedError

    def focus(self, window: int) -> None:
        raise NotImplementedError

    def close(self, window: int) -> None:
        raise NotImplementedError

    def raise_window(self, window: int) -> None:
        raise NotImplementedError

"""The interface every window source implements.

The manager only talks to this, so X11, Wayland and remote desktops can all
feed windows into the same layouts and workspaces.
"""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Iterator


@dataclass
class Geometry:
    x: int
    y: int
    width: int
    height: int


@dataclass
class BackendEvent:
    kind: str  # "map", "unmap", "destroy", "configure", "key", "property", "message"
    window: int
    data: dict


class Backend(ABC):
    name = "base"

    @abstractmethod
    def connect(self) -> None:
        """Open the connection and claim the window manager role."""

    @abstractmethod
    def events(self) -> Iterator[BackendEvent]:
        """Yield events forever, in server order."""

    @abstractmethod
    def screen_geometry(self) -> Geometry: ...

    @abstractmethod
    def move_resize(self, window: int, geometry: Geometry) -> None: ...

    @abstractmethod
    def map(self, window: int) -> None: ...

    @abstractmethod
    def unmap(self, window: int) -> None: ...

    @abstractmethod
    def focus(self, window: int) -> None: ...

    @abstractmethod
    def close(self, window: int) -> None:
        """Ask the client to close politely, kill it only as a fallback."""

    @abstractmethod
    def raise_window(self, window: int) -> None: ...

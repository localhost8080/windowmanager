"""Workspaces hold ordered windows; the manager shows one at a time."""

from dataclasses import dataclass, field


@dataclass
class Workspace:
    index: int
    windows: list[int] = field(default_factory=list)
    focused: int | None = None


class Workspaces:
    def __init__(self, count: int) -> None:
        self.items = [Workspace(i) for i in range(count)]
        self.current = 0

    @property
    def active(self) -> Workspace:
        return self.items[self.current]

    def add(self, window: int, index: int | None = None) -> None:
        self.items[self.current if index is None else index].windows.append(window)

    def remove(self, window: int) -> None:
        for ws in self.items:
            if window in ws.windows:
                ws.windows.remove(window)
                if ws.focused == window:
                    ws.focused = ws.windows[-1] if ws.windows else None

    def find(self, window: int) -> Workspace | None:
        return next((ws for ws in self.items if window in ws.windows), None)

    def switch(self, index: int) -> bool:
        """Switch workspace. Returns True when the visible set changed."""
        if not 0 <= index < len(self.items) or index == self.current:
            return False
        self.current = index
        return True

    def move_window(self, window: int, index: int) -> None:
        self.remove(window)
        self.add(window, index)

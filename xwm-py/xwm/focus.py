"""Focus policy, kept separate because it is where the races live.

Races to handle here: focus requests that cross a window being destroyed,
EnterNotify events caused by our own restacking, and clients that map and
immediately ask for focus. Track the last request serial so stale events
can be ignored.
"""

import logging

log = logging.getLogger(__name__)


class Focus:
    def __init__(self) -> None:
        self.current: int | None = None
        self.pending: int | None = None
        self.ignore_enter_until: int = 0  # sequence number to ignore EnterNotify below

    def request(self, window: int | None) -> None:
        """Record intent. The backend call happens in the manager."""
        self.pending = window

    def confirm(self, window: int | None) -> None:
        self.current = window
        if self.pending == window:
            self.pending = None

    def window_gone(self, window: int) -> int | None:
        """Drop a destroyed window. Returns the id to focus next, if any."""
        if self.current == window:
            self.current = None
        if self.pending == window:
            self.pending = None
        # TODO: pick the previously focused window on this workspace.
        return None

    def should_follow_mouse(self, sequence: int) -> bool:
        return sequence >= self.ignore_enter_until

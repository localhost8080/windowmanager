"""ICCCM: the older contract between a client and its window manager."""

from dataclasses import dataclass

from . import protocol

# WM_STATE values written onto managed windows.
WITHDRAWN, NORMAL, ICONIC = 0, 1, 3


@dataclass
class SizeHints:
    min_size: tuple[int, int] | None = None
    max_size: tuple[int, int] | None = None
    increments: tuple[int, int] | None = None
    base_size: tuple[int, int] | None = None


@dataclass
class WmHints:
    accepts_input: bool = True  # the input field of WM_HINTS
    urgent: bool = False
    initial_iconic: bool = False


class Icccm:
    def __init__(self, conn: protocol.Connection) -> None:
        self.conn = conn

    def read_normal_hints(self, window: int) -> SizeHints:
        # TODO: GetProperty WM_NORMAL_HINTS and decode the flags.
        return SizeHints()

    def read_wm_hints(self, window: int) -> WmHints:
        # TODO: GetProperty WM_HINTS. Input=False means use WM_TAKE_FOCUS.
        return WmHints()

    def supports_delete(self, window: int) -> bool:
        # TODO: look for WM_DELETE_WINDOW in WM_PROTOCOLS.
        return True

    def send_delete(self, window: int) -> None:
        # TODO: SendEvent a WM_PROTOCOLS ClientMessage carrying WM_DELETE_WINDOW.
        pass

    def set_wm_state(self, window: int, state: int) -> None:
        # TODO: ChangeProperty WM_STATE.
        pass

    def synthetic_configure_notify(self, window: int, x: int, y: int, w: int, h: int) -> None:
        """Tell a client its real geometry after we ignore or alter its request."""
        # TODO: SendEvent ConfigureNotify, required by ICCCM section 4.1.5.
        pass

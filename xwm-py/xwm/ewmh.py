"""EWMH: the hints that let pagers, panels and apps talk to the window manager."""

from . import protocol

SUPPORTED = [
    "_NET_SUPPORTED",
    "_NET_CLIENT_LIST",
    "_NET_NUMBER_OF_DESKTOPS",
    "_NET_CURRENT_DESKTOP",
    "_NET_ACTIVE_WINDOW",
    "_NET_WM_NAME",
    "_NET_WM_STATE",
    "_NET_WM_STATE_FULLSCREEN",
    "_NET_WM_DESKTOP",
    "_NET_CLOSE_WINDOW",
    "_NET_SUPPORTING_WM_CHECK",
]


class Ewmh:
    def __init__(self, conn: protocol.Connection) -> None:
        self.conn = conn
        self.atoms: dict[str, int] = {}

    def advertise_support(self) -> None:
        """Intern atoms, create the check window, set _NET_SUPPORTED on the root."""
        # TODO: intern every name in SUPPORTED, then ChangeProperty on the root.

    def set_client_list(self, windows: list[int]) -> None:
        # TODO: _NET_CLIENT_LIST on the root, in mapping order.
        pass

    def set_current_desktop(self, index: int) -> None:
        # TODO: _NET_CURRENT_DESKTOP on the root.
        pass

    def set_active_window(self, window: int | None) -> None:
        # TODO: _NET_ACTIVE_WINDOW on the root, None means no window.
        pass

    def handle_client_message(self, window: int, name: str, data: list[int]) -> None:
        """React to requests such as _NET_ACTIVE_WINDOW and _NET_CLOSE_WINDOW."""
        # TODO: dispatch on name and call back into the manager.
        pass

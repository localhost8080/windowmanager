"""Remote window sources (idea, not started).

Each remote session shows up as one or more windows in the local layouts:
  * VNC: a framebuffer window per remote desktop (RFB protocol)
  * SSH: tunnel an X11 or Wayland display from another machine
  * RDP and other remote desktop protocols later
"""

from dataclasses import dataclass

from .wayland import WaylandBackend


@dataclass
class RemoteTarget:
    host: str
    protocol: str  # "vnc", "ssh-x11", "ssh-wayland"
    port: int | None = None
    user: str | None = None


class VncBackend(WaylandBackend):
    """Placeholder: reuses the stub interface until the RFB client exists."""

    name = "vnc"

    def __init__(self, target: RemoteTarget) -> None:
        self.target = target


class SshTunnelBackend(WaylandBackend):
    """Placeholder: spawn `ssh -X` style forwarding and wrap the remote display."""

    name = "ssh"

    def __init__(self, target: RemoteTarget) -> None:
        self.target = target

# xwm

An X11 window manager that speaks the raw X11 protocol over the socket, with no Xlib and no xcb. Tiling and stacking layouts, workspaces, and EWMH and ICCCM support.

This is scaffolding only. The structure is in place and most functions are stubs marked `TODO`. It may not run yet, and there are no tests yet.

## The hard problem

Correct handling of real client behaviour, focus and event races. Real clients map and ask for focus in the same breath, destroy windows while we are moving them, and send configure requests we have to answer even when we ignore them.

## The bar

- Automated conformance tests under a virtual display
- 100 or more windows from real clients with no leaks
- Measured event latency

## Layout

```
xwm/
  __main__.py      command line entry point
  protocol.py      raw X11 wire protocol: socket, handshake, requests, events
  manager.py       window manager state and event handlers
  layouts.py       tiling (master and stack) and stacking layouts
  workspaces.py    workspaces and which window sits on which
  focus.py         focus policy and the places races happen
  ewmh.py          EWMH hints for panels, pagers and apps
  icccm.py         ICCCM hints, WM_DELETE_WINDOW, synthetic ConfigureNotify
  metrics.py       event latency samples
  backends/
    base.py        the interface every window source implements
    x11.py         the X11 backend, built on protocol.py
    wayland.py     Wayland backend (stub)
    remote.py      VNC and SSH backends (stubs)
```

The manager only talks to the `Backend` interface in `backends/base.py`. That is what makes the features below possible without rewriting the layouts and workspaces.

## Running it (once it works)

```
python -m xwm --display :1
```

Meant to be run under a virtual display such as Xvfb while developing, not on your main session.

## Features to add

- **More than X11.** Support compositing systems such as Wayland, so one window manager can display windows from different systems in one place, sharing the same layouts and workspaces.
- **Remote desktops.** Support SSH tunnelling and other remote desktop options, such as VNC, so a remote session shows up as windows alongside local ones.
- **Themes.** Compatibility with Blackbox and Enlightenment E16 themes, so existing themes work unchanged.

## Data

None needed.

## Licence

MIT. See `LICENSE`.

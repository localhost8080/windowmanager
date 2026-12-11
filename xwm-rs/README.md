# xwm

An X11 window manager that speaks the raw X11 protocol over the socket, with no Xlib and no xcb. Tiling and stacking layouts, workspaces, and EWMH and ICCCM support.

This is scaffolding only. The structure is in place and most functions are stubs marked `TODO`. It compiles, but most functions are `todo!()`, so it will panic when run, and there are no tests yet.

## The hard problem

Correct handling of real client behaviour, focus and event races. Real clients map and ask for focus in the same breath, destroy windows while we are moving them, and send configure requests we have to answer even when we ignore them.

## The bar

- Automated conformance tests under a virtual display
- 100 or more windows from real clients with no leaks
- Measured event latency

## Layout

```
Cargo.toml
src/
  main.rs          command line entry point
  protocol.rs      raw X11 wire protocol: socket, handshake, requests, events
  manager.rs       window manager state and event handling
  layouts.rs       tiling (master and stack) and stacking layouts
  workspaces.rs    workspaces and which window sits on which
  focus.rs         focus policy and the places races happen
  ewmh.rs          EWMH hints for panels, pagers and apps
  icccm.rs         ICCCM hints, WM_DELETE_WINDOW, synthetic ConfigureNotify
  metrics.rs       event latency samples
  backends/
    mod.rs         the Backend trait every window source implements
    x11.rs         the X11 backend, built on protocol.rs
    wayland.rs     Wayland backend (stub)
    remote.rs      VNC and SSH backends (stubs)
```

The manager only talks to the `Backend` trait in `backends/mod.rs`. That is what makes the features below possible without rewriting the layouts and workspaces. No dependencies: everything is the Rust standard library.

## Running it (once it works)

```
cargo run -- --display :1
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

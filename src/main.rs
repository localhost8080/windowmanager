//! xwm: an X11 window manager built on the raw wire protocol.
#![allow(dead_code)] // scaffolding: remove once the stubs are filled in


mod backends;
mod ewmh;
mod focus;
mod icccm;
mod layouts;
mod manager;
mod metrics;
mod protocol;
mod workspaces;

use backends::x11::X11Backend;
use manager::WindowManager;

struct Args {
    display: String,
    layout: String,
    workspaces: usize,
}

fn parse_args() -> Args {
    let mut args = Args {
        display: std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into()),
        layout: "tiling".into(),
        workspaces: 9,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--display" => args.display = it.next().unwrap_or(args.display),
            "--layout" => args.layout = it.next().unwrap_or(args.layout),
            "--workspaces" => {
                args.workspaces = it.next().and_then(|v| v.parse().ok()).unwrap_or(9)
            }
            _ => eprintln!("unknown flag {flag}"),
        }
    }
    args
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args();
    let backend = X11Backend::new(&args.display);
    let mut wm = WindowManager::new(vec![Box::new(backend)], &args.layout, args.workspaces);
    wm.run()
}

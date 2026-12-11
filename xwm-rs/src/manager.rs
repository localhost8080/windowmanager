//! The window manager: owns the state and reacts to backend events.

use std::collections::HashMap;

use crate::backends::{Backend, BackendEvent, Error, EventKind};
use crate::focus::Focus;
use crate::layouts::{self, Layout};
use crate::metrics::Metrics;
use crate::workspaces::Workspaces;

pub struct WindowManager {
    backends: Vec<Box<dyn Backend>>,
    layout: Box<dyn Layout>,
    workspaces: Workspaces,
    focus: Focus,
    metrics: Metrics,
    /// window id -> index of the backend that owns it
    owner: HashMap<u32, usize>,
}

impl WindowManager {
    pub fn new(backends: Vec<Box<dyn Backend>>, layout: &str, workspaces: usize) -> Self {
        WindowManager {
            backends,
            layout: layouts::by_name(layout),
            workspaces: Workspaces::new(workspaces),
            focus: Focus::default(),
            metrics: Metrics::default(),
            owner: HashMap::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), Error> {
        for backend in &mut self.backends {
            backend.connect()?;
        }
        // TODO: one thread or poll loop per backend; a single loop is enough for now.
        loop {
            let event = self.backends[0].next_event()?;
            let started = self.metrics.start();
            self.dispatch(0, event);
            self.metrics.record(event.kind.as_str(), started);
        }
    }

    fn dispatch(&mut self, backend: usize, event: BackendEvent) {
        match event.kind {
            EventKind::Map => self.on_map(backend, event),
            EventKind::Unmap | EventKind::Destroy => self.forget(event.window),
            EventKind::Configure => self.relayout(), // see on_configure notes below
            EventKind::Enter => {
                if self.focus.should_follow_mouse(event.sequence) {
                    self.set_focus(Some(event.window));
                }
            }
            // TODO: key bindings, EWMH client messages, property changes.
            EventKind::Key | EventKind::Message | EventKind::Property => {}
        }
    }

    /// A client asked to be shown. Manage it, tile it, then map it.
    fn on_map(&mut self, backend: usize, event: BackendEvent) {
        self.owner.insert(event.window, backend);
        self.workspaces.add(event.window, None);
        self.relayout();
        self.backends[backend].map(event.window);
        self.set_focus(Some(event.window));
    }

    // Tiled windows ignore their own size requests but must still be told
    // their real geometry (ICCCM synthetic ConfigureNotify).

    fn set_focus(&mut self, window: Option<u32>) {
        self.focus.request(window);
        if let Some(w) = window {
            if let Some(&b) = self.owner.get(&w) {
                self.backends[b].focus(w);
            }
        }
        self.focus.confirm(window);
    }

    /// Release every record of a window. Leaks here break the 100 window bar.
    fn forget(&mut self, window: u32) {
        self.workspaces.remove(window);
        self.owner.remove(&window);
        let next = self.focus.window_gone(window);
        self.set_focus(next);
        self.relayout();
    }

    fn relayout(&mut self) {
        let windows = self.workspaces.active().windows.clone();
        let Some(first) = windows.first() else { return };
        let area = self.backends[self.owner[first]].screen_geometry();
        for (window, geometry) in self.layout.arrange(&windows, area) {
            self.backends[self.owner[&window]].move_resize(window, geometry);
        }
    }

    #[allow(dead_code)]
    fn switch_workspace(&mut self, index: usize) {
        let old = self.workspaces.active().windows.clone();
        if !self.workspaces.switch(index) {
            return;
        }
        for window in old {
            self.backends[self.owner[&window]].unmap(window);
        }
        for window in self.workspaces.active().windows.clone() {
            self.backends[self.owner[&window]].map(window);
        }
        self.relayout();
    }
}

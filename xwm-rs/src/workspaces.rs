//! Workspaces hold ordered windows; the manager shows one at a time.

#[derive(Default)]
pub struct Workspace {
    pub windows: Vec<u32>,
    pub focused: Option<u32>,
}

pub struct Workspaces {
    items: Vec<Workspace>,
    pub current: usize,
}

impl Workspaces {
    pub fn new(count: usize) -> Self {
        Workspaces { items: (0..count).map(|_| Workspace::default()).collect(), current: 0 }
    }

    pub fn active(&self) -> &Workspace {
        &self.items[self.current]
    }

    pub fn add(&mut self, window: u32, index: Option<usize>) {
        let i = index.unwrap_or(self.current);
        self.items[i].windows.push(window);
    }

    pub fn remove(&mut self, window: u32) {
        for ws in &mut self.items {
            ws.windows.retain(|w| *w != window);
            if ws.focused == Some(window) {
                ws.focused = ws.windows.last().copied();
            }
        }
    }

    pub fn find(&self, window: u32) -> Option<usize> {
        self.items.iter().position(|ws| ws.windows.contains(&window))
    }

    /// Switch workspace. Returns true when the visible set changed.
    pub fn switch(&mut self, index: usize) -> bool {
        if index >= self.items.len() || index == self.current {
            return false;
        }
        self.current = index;
        true
    }

    pub fn move_window(&mut self, window: u32, index: usize) {
        self.remove(window);
        self.add(window, Some(index));
    }
}

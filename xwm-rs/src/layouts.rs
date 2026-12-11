//! Layouts turn an ordered list of window ids into geometry.

use std::collections::HashMap;

use crate::backends::Geometry;

pub trait Layout {
    /// Return the geometry for each window id.
    fn arrange(&self, windows: &[u32], area: Geometry) -> HashMap<u32, Geometry>;
}

/// Master and stack: one big window on the left, the rest stacked right.
pub struct Tiling {
    pub master_ratio: f32,
    pub gap: u32,
}

impl Layout for Tiling {
    fn arrange(&self, windows: &[u32], area: Geometry) -> HashMap<u32, Geometry> {
        let mut out = HashMap::new();
        match windows {
            [] => {}
            [only] => {
                out.insert(*only, area);
            }
            [master, rest @ ..] => {
                let master_w = (area.width as f32 * self.master_ratio) as u32;
                out.insert(
                    *master,
                    Geometry { width: master_w - self.gap, ..area },
                );
                let height = area.height / rest.len() as u32;
                for (i, window) in rest.iter().enumerate() {
                    out.insert(
                        *window,
                        Geometry {
                            x: area.x + master_w as i32,
                            y: area.y + (i as u32 * height) as i32,
                            width: area.width - master_w,
                            height,
                        },
                    );
                }
            }
        }
        out
    }
}

/// Floating windows keep their own geometry; this only fixes the order.
pub struct Stacking;

impl Layout for Stacking {
    fn arrange(&self, windows: &[u32], area: Geometry) -> HashMap<u32, Geometry> {
        // TODO: remember each window's requested geometry and cascade new ones.
        windows
            .iter()
            .map(|w| (*w, Geometry { x: area.x + 40, y: area.y + 40, width: 800, height: 600 }))
            .collect()
    }
}

pub fn by_name(name: &str) -> Box<dyn Layout> {
    match name {
        "stacking" => Box::new(Stacking),
        _ => Box::new(Tiling { master_ratio: 0.55, gap: 4 }),
    }
}

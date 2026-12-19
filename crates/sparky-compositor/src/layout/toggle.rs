use std::time::Instant;

use smithay::desktop::layer_map_for_output;
use sparky_ipc::{GlassRect, Toggle};
use sparky_tiling::{Rect, WindowId};

use crate::layout::minimize::{Candidate, Plan, plan};
use crate::motion::genie::{Genie, Way};
use crate::state::Sparky;

impl Sparky {
    pub fn toggle(&mut self, windows: &[u64], namespace: &str, icon: GlassRect) -> Toggle {
        let candidates = self.candidates(windows);
        let target = self.dock_icon(namespace, icon);
        match plan(&candidates) {
            Plan::Absent => Toggle::Absent,
            Plan::Minimize(ids) => {
                let frames = self.frames_of(&ids);
                for id in &ids {
                    self.desktop.minimize(*id);
                }
                self.relayout();
                self.animate(frames, target, Way::Minimize);
                Toggle::Minimized
            }
            Plan::Restore(ids) => {
                for id in &ids {
                    self.desktop.restore(*id);
                }
                self.relayout();
                let frames = self.frames_of(&ids);
                self.animate(frames, target, Way::Restore);
                Toggle::Restored
            }
        }
    }

    fn candidates(&self, windows: &[u64]) -> Vec<Candidate> {
        let here = self.desktop.active_workspace();
        windows
            .iter()
            .map(|id| WindowId(*id))
            .filter(|id| self.windows.get(*id).is_some())
            .map(|window| Candidate {
                window,
                here: here.is_some() && self.desktop.workspace_of(window) == here,
                minimized: self.desktop.is_minimized(window),
            })
            .collect()
    }

    fn frames_of(&self, ids: &[WindowId]) -> Vec<(WindowId, Rect)> {
        self.desktop
            .arrange()
            .into_iter()
            .flat_map(|(_, placements)| placements)
            .filter(|placement| ids.contains(&placement.window))
            .map(|placement| (placement.window, placement.frame))
            .collect()
    }

    fn animate(&mut self, frames: Vec<(WindowId, Rect)>, icon: Option<Rect>, way: Way) {
        let Some(icon) = icon else {
            return;
        };
        let now = Instant::now();
        for (window, frame) in frames {
            self.genies
                .begin(Genie::new(window, frame, icon, way, now), now);
        }
        self.needs_render = true;
    }

    fn dock_icon(&self, namespace: &str, icon: GlassRect) -> Option<Rect> {
        if icon.width <= 0 || icon.height <= 0 {
            return None;
        }
        self.space.outputs().find_map(|output| {
            let origin = self.space.output_geometry(output)?.loc;
            let map = layer_map_for_output(output);
            let layer = map.layers().find(|layer| layer.namespace() == namespace)?;
            let place = map.layer_geometry(layer)?.loc;
            Some(Rect::new(
                origin.x + place.x + icon.x,
                origin.y + place.y + icon.y,
                icon.width,
                icon.height,
            ))
        })
    }
}

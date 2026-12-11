use std::time::Instant;

use smithay::utils::{Logical, Point};
use sparky_tiling::Placement;

use crate::motion::slides::Shown;
use crate::render::border;
use crate::state::Sparky;

impl Sparky {
    pub fn watch_workspaces(&mut self, arrangement: &[(String, Vec<Placement>)]) {
        let shown = self
            .desktop
            .monitors()
            .iter()
            .map(|monitor| Shown {
                output: monitor.name.clone(),
                workspace: monitor.active,
                width: monitor.screen.full.width,
                placements: arrangement
                    .iter()
                    .find(|(name, _)| name == &monitor.name)
                    .map(|(_, placements)| placements.clone())
                    .unwrap_or_default(),
            })
            .collect();
        self.slides.observe(shown, Instant::now());
    }

    pub fn content_origin(&self, placement: &Placement) -> Point<i32, Logical> {
        let content = border::content(
            placement.frame,
            border::border_width(placement, self.border()),
        );
        Point::from((content.x, content.y))
    }
}

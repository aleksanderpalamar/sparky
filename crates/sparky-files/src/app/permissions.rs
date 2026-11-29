use std::path::PathBuf;

use crate::app::state::Files;
use crate::domain::permissions::{Bit, apply, wanted};

impl Files {
    pub(super) fn read_modes(&self, paths: &[PathBuf]) -> Vec<(PathBuf, u32)> {
        paths
            .iter()
            .filter_map(|path| {
                let mode = self.services.permissions.mode(path).ok()?;
                Some((path.clone(), mode))
            })
            .collect()
    }

    pub fn toggle_permission(&mut self, bit: Bit) {
        let Some(targets) = self.details.as_ref().map(|details| details.modes.clone()) else {
            return;
        };
        let modes: Vec<u32> = targets.iter().map(|(_, mode)| *mode).collect();
        let enabled = wanted(&modes, bit);
        let mut failure = None;
        for (path, _) in &targets {
            let permissions = &self.services.permissions;
            let changed = permissions
                .mode(path)
                .and_then(|current| permissions.set_mode(path, apply(current, bit, enabled)));
            if let Err(error) = changed {
                failure.get_or_insert_with(|| format!("{}: {error}", self.shown(path)));
            }
        }
        let paths: Vec<PathBuf> = targets.into_iter().map(|(path, _)| path).collect();
        let fresh = self.read_modes(&paths);
        if let Some(details) = self.details.as_mut() {
            if let [(_, mode)] = fresh.as_slice() {
                details.permissions = *mode;
            }
            details.modes = fresh;
        }
        if let Some(failure) = failure {
            self.fail(failure);
        }
    }
}

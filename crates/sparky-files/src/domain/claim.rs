use std::path::{Path, PathBuf};

use crate::domain::transfer::{Action, Step};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Claim {
    reads: Vec<PathBuf>,
    writes: Vec<PathBuf>,
}

impl Claim {
    pub fn of(steps: &[Step]) -> Self {
        let mut claim = Self::default();
        for step in steps {
            match step.action {
                Action::Copy => claim.reads.push(step.source.clone()),
                Action::Move => claim.writes.push(step.source.clone()),
            }
            claim.writes.push(step.target.clone());
        }
        claim
    }

    pub fn reading(paths: &[PathBuf]) -> Self {
        Self {
            reads: paths.to_vec(),
            writes: Vec::new(),
        }
    }

    pub fn clashes(&self, other: &Claim) -> bool {
        touches(&self.writes, &other.reads)
            || touches(&self.writes, &other.writes)
            || touches(&other.writes, &self.reads)
    }
}

fn touches(writes: &[PathBuf], used: &[PathBuf]) -> bool {
    writes
        .iter()
        .any(|written| used.iter().any(|path| nested(written, path)))
}

fn nested(a: &Path, b: &Path) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

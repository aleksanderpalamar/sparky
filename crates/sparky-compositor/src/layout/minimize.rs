use sparky_tiling::WindowId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub window: WindowId,
    pub here: bool,
    pub minimized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Minimize(Vec<WindowId>),
    Restore(Vec<WindowId>),
    Absent,
}

pub fn plan(candidates: &[Candidate]) -> Plan {
    let here: Vec<&Candidate> = candidates
        .iter()
        .filter(|candidate| candidate.here)
        .collect();
    let shown = ids(here.iter().filter(|candidate| !candidate.minimized));
    if !shown.is_empty() {
        return Plan::Minimize(shown);
    }
    match ids(here.iter()) {
        hidden if hidden.is_empty() => Plan::Absent,
        hidden => Plan::Restore(hidden),
    }
}

fn ids<'a>(candidates: impl Iterator<Item = &'a &'a Candidate>) -> Vec<WindowId> {
    candidates.map(|candidate| candidate.window).collect()
}

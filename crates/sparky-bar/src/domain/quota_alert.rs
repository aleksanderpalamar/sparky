use super::agents::Snapshot;

const ATTENTION: u8 = 75;
const CRITICAL: u8 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alert {
    Normal,
    Attention,
    Critical,
}

pub fn alert(snapshot: &Snapshot) -> Alert {
    let highest = snapshot
        .agents
        .iter()
        .flat_map(|agent| &agent.quotas)
        .map(|quota| quota.used_percent)
        .max()
        .unwrap_or(0);
    match highest {
        used if used >= CRITICAL => Alert::Critical,
        used if used >= ATTENTION => Alert::Attention,
        _ => Alert::Normal,
    }
}

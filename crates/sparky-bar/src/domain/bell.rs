use sparky_notifications::domain::Snapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bell {
    Normal,
    Unread,
    Silenced,
}

pub fn bell(snapshot: &Snapshot, seen: u32) -> Bell {
    match (snapshot.dnd, newest(snapshot) > seen) {
        (true, _) => Bell::Silenced,
        (false, true) => Bell::Unread,
        (false, false) => Bell::Normal,
    }
}

pub fn newest(snapshot: &Snapshot) -> u32 {
    snapshot.items.iter().map(|card| card.id).max().unwrap_or(0)
}

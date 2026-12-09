use sparky_notifications::domain::{Card, Notification, Snapshot, Urgency};

pub fn snapshot(dnd: bool, ids: &[u32]) -> Snapshot {
    Snapshot {
        revision: ids.len() as u64,
        dnd,
        items: ids.iter().map(|&id| card(id)).collect(),
    }
}

fn card(id: u32) -> Card {
    Card {
        id,
        created_ms: u64::from(id),
        notification: Notification {
            app: "teste".to_owned(),
            icon: String::new(),
            picture: None,
            title: format!("aviso {id}"),
            body: String::new(),
            actions: Vec::new(),
            urgency: Urgency::default(),
        },
        active: true,
    }
}

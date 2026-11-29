use crate::domain::context::Action;

pub const PALETTE_HEIGHT: f32 = 56.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Item {
        action: Action,
        label: &'static str,
        shortcut: &'static str,
        enabled: bool,
    },
    Check {
        action: Action,
        label: &'static str,
        checked: bool,
    },
    Palette,
    Separator,
}

impl Row {
    pub fn action(self) -> Option<Action> {
        match self {
            Self::Item { action, .. } | Self::Check { action, .. } => Some(action),
            Self::Palette | Self::Separator => None,
        }
    }

    pub fn offers(self, sought: Action) -> bool {
        match self {
            Self::Item {
                action, enabled, ..
            } => enabled && action == sought,
            Self::Check { action, .. } => action == sought,
            Self::Palette => matches!(sought, Action::Tag(Some(_))),
            Self::Separator => false,
        }
    }

    pub fn is_disabled(self, sought: Action) -> bool {
        matches!(self, Self::Item { action, enabled: false, .. } if action == sought)
    }
}

pub fn height(rows: &[Row]) -> f32 {
    12.0 + rows
        .iter()
        .map(|row| match row {
            Row::Item { .. } | Row::Check { .. } => 32.0,
            Row::Palette => PALETTE_HEIGHT,
            Row::Separator => 10.0,
        })
        .sum::<f32>()
}

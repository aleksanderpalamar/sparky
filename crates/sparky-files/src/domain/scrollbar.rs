pub const MIN_THUMB: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub top: usize,
    pub visible: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thumb {
    pub offset: f32,
    pub length: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leap {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Grip {
    #[default]
    Idle,
    Holding {
        from: f32,
        offset: f32,
    },
}

impl Span {
    pub fn thumb(self, track: f32) -> Option<Thumb> {
        let hidden = self.hidden();
        if hidden == 0 || track <= 0.0 {
            return None;
        }
        let share = self.visible as f32 / self.total as f32;
        let length = (track * share).max(MIN_THUMB).min(track);
        let offset = (track - length) * self.top.min(hidden) as f32 / hidden as f32;
        Some(Thumb { offset, length })
    }

    pub fn top_at(self, track: f32, offset: f32) -> usize {
        let Some(thumb) = self.thumb(track) else {
            return 0;
        };
        let room = track - thumb.length;
        if room <= 0.0 {
            return 0;
        }
        let share = offset.clamp(0.0, room) / room;
        (share * self.hidden() as f32).round() as usize
    }

    fn hidden(self) -> usize {
        self.total.saturating_sub(self.visible)
    }
}

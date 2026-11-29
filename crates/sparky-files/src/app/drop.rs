use std::mem;
use std::path::PathBuf;

use iced::keyboard::Modifiers;
use iced::{Point, Task};

use crate::app::jobs::Origin;
use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::domain::clip::Clip;
use crate::domain::drop::{DropTarget, Override, action};
use crate::domain::transfer::Action;
use crate::i18n;

const THRESHOLD: f32 = 8.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Gesture {
    Idle,
    Pressed {
        index: usize,
        at: Point,
        from: PathBuf,
    },
    Dragging {
        names: Vec<String>,
        from: PathBuf,
        over: Option<DropTarget>,
    },
}

impl Files {
    pub fn pressed(&mut self, index: usize) {
        let pointing = matches!(self.mode, Mode::Browse | Mode::Filter);
        let allowed = pointing && self.sidebar_page.is_none() && !self.in_trash();
        self.gesture = match allowed {
            true => Gesture::Pressed {
                index,
                at: self.pointer,
                from: self.location.clone(),
            },
            false => Gesture::Idle,
        };
    }

    pub fn pointer_moved(&mut self, point: Point) -> Task<Message> {
        self.pointer = point;
        self.start_drag(point);
        self.leave_window(point)
    }

    fn start_drag(&mut self, point: Point) {
        let Gesture::Pressed { index, at, .. } = self.gesture else {
            return;
        };
        if self.mode != Mode::Browse {
            return;
        }
        if at.distance(point) < THRESHOLD {
            return;
        }
        let names = match self.live_gesture() {
            true => self.dragged(index),
            false => Vec::new(),
        };
        self.gesture = match names.is_empty() {
            true => Gesture::Idle,
            false => Gesture::Dragging {
                names,
                from: self.location.clone(),
                over: None,
            },
        };
    }

    pub fn hover(&mut self, target: DropTarget) {
        if let Gesture::Dragging { over, .. } = &mut self.gesture {
            *over = Some(target);
        }
    }

    pub fn unhover(&mut self, target: DropTarget) {
        if let Gesture::Dragging { over, .. } = &mut self.gesture
            && *over == Some(target)
        {
            *over = None;
        }
    }

    pub fn hold_keys(&mut self, modifiers: Modifiers) {
        self.keys = modifiers;
        self.held = Override::from_keys(modifiers.control(), modifiers.shift());
    }

    pub fn cancel_drag(&mut self) -> bool {
        let dragging = matches!(self.gesture, Gesture::Dragging { .. });
        self.gesture = Gesture::Idle;
        dragging
    }

    pub fn is_drop_target(&self, target: DropTarget) -> bool {
        self.live_gesture()
            && matches!(&self.gesture, Gesture::Dragging { over: Some(over), .. } if *over == target)
    }

    pub fn drag_status(&self) -> Option<String> {
        let Gesture::Dragging { names, .. } = &self.gesture else {
            return None;
        };
        if !self.live_gesture() {
            return None;
        }
        Some(i18n::counted("drag-hint", names.len()))
    }

    pub fn released(&mut self) -> Task<Message> {
        let live = self.live_gesture();
        let gesture = mem::replace(&mut self.gesture, Gesture::Idle);
        if let Gesture::Pressed { index, from, .. } = &gesture
            && *from == self.location
        {
            return self.single_click(*index);
        }
        let Gesture::Dragging {
            names,
            over: Some(target),
            ..
        } = gesture
        else {
            return Task::none();
        };
        if !live {
            return Task::none();
        }
        if let DropTarget::Bookmarks | DropTarget::Bookmark(_) = target {
            self.bookmark_dropped(names);
            return Task::none();
        }
        if target == DropTarget::Trash {
            self.trash_or_ask(names);
            return Task::none();
        }
        let Some(into) = self.drop_folder(&names, target) else {
            return Task::none();
        };
        let paths: Vec<PathBuf> = names.iter().map(|name| self.location.join(name)).collect();
        if paths
            .iter()
            .all(|path| path.parent() == Some(into.as_path()))
        {
            return Task::none();
        }
        let disk = self.services.disk.as_ref();
        let source = disk.device(&self.location);
        let same = source.is_some() && source == disk.device(&into);
        let clip = match action(self.held, same) {
            Action::Copy => Clip::Copy(paths),
            Action::Move => Clip::Cut(paths),
        };
        self.transfer_from(clip, into, Origin::Dropped)
    }

    pub(super) fn live_gesture(&self) -> bool {
        match &self.gesture {
            Gesture::Idle => false,
            Gesture::Pressed { from, .. } | Gesture::Dragging { from, .. } => {
                *from == self.location
            }
        }
    }

    fn drop_folder(&self, names: &[String], target: DropTarget) -> Option<PathBuf> {
        match target {
            DropTarget::Entry(index) => {
                let entry = self.listing.get(index)?;
                (entry.is_directory() && !names.contains(&entry.name))
                    .then(|| self.location.join(&entry.name))
            }
            DropTarget::Place(index) => self.places.get(index).map(|place| place.path.clone()),
            DropTarget::Tab(index) => self
                .tabs
                .stored(index)
                .filter(|tab| tab.sidebar_page.is_none() && tab.search.is_none())
                .map(|tab| tab.location.clone()),
            DropTarget::Trash | DropTarget::Bookmarks | DropTarget::Bookmark(_) => None,
        }
    }

    fn dragged(&self, index: usize) -> Vec<String> {
        let Some(entry) = self.listing.get(index) else {
            return Vec::new();
        };
        match self.listing.is_marked(entry) {
            true => self.listing.chosen(),
            false => vec![entry.name.clone()],
        }
    }
}

use std::time::Instant;

use iced::Task;
use iced::keyboard::{Key, Modifiers};

use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::domain::preferences::Change;
use crate::domain::typing::{PREFIX_TIMEOUT, Typing, prefix_match};

impl Files {
    pub fn set_typing(&mut self, typing: Typing) {
        self.typing = typing;
        self.store_change(Change::Typing(typing));
    }

    pub(super) fn typed_key(&mut self, key: &Key, modifiers: Modifiers) -> Option<Task<Message>> {
        let free = self.mode == Mode::Browse && self.context.is_none() && self.open_with.is_none();
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        let Key::Character(text) = key.as_ref() else {
            return None;
        };
        if !free || !plain || text.is_empty() {
            return None;
        }
        match self.typing {
            Typing::Shortcuts => None,
            Typing::Search if self.chooser.is_none() => self.type_search(text),
            Typing::Search => None,
            Typing::Path => {
                let task = self.begin_location();
                self.input.push_str(text);
                Some(task)
            }
            Typing::Prefix if self.sidebar_page.is_none() => {
                self.select_prefix(text);
                Some(Task::none())
            }
            Typing::Prefix => None,
        }
    }

    fn type_search(&mut self, text: &str) -> Option<Task<Message>> {
        let task = self.begin_search();
        if self.mode != Mode::Search {
            return None;
        }
        self.input = text.to_owned();
        Some(task)
    }

    fn select_prefix(&mut self, text: &str) {
        let expired = self
            .prefix_at
            .is_none_or(|at| at.elapsed() >= PREFIX_TIMEOUT);
        if expired {
            self.prefix.clear();
        }
        self.prefix.push_str(text);
        self.prefix_at = Some(Instant::now());
        let names: Vec<&str> = self
            .listing
            .visible()
            .map(|entry| entry.name.as_str())
            .collect();
        if let Some(index) = prefix_match(&names, self.listing.cursor(), &self.prefix) {
            self.listing.select(index);
        }
    }
}

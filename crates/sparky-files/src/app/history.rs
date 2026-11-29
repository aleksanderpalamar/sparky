use iced::Task;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::history::Visit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Travel {
    Back,
    Forward,
}

impl Files {
    pub fn here(&self) -> Visit {
        match (&self.network_uri, self.sidebar_page) {
            (Some(uri), _) => Visit::Remote(uri.clone()),
            (None, Some(page)) => Visit::Sidebar(page),
            (None, None) => Visit::Folder(self.location.clone()),
        }
    }

    pub fn back(&mut self) -> Task<Message> {
        match self.history.previous().cloned() {
            Some(target) => self.travel(Travel::Back, target),
            None => Task::none(),
        }
    }

    pub fn forward(&mut self) -> Task<Message> {
        match self.history.next().cloned() {
            Some(target) => self.travel(Travel::Forward, target),
            None => Task::none(),
        }
    }

    pub(super) fn remember(&mut self, left: Visit) {
        if left != self.here() {
            self.history.visit(left);
        }
    }

    pub(super) fn arrived_remote(&mut self, left: Visit) {
        match self.traveling.take() {
            Some((travel, from)) => self.moved(travel, from),
            None => self.remember(left),
        }
    }

    fn travel(&mut self, travel: Travel, target: Visit) -> Task<Message> {
        let left = self.here();
        let arrived = match target {
            Visit::Remote(uri) => {
                self.traveling = Some((travel, left));
                return self.load_network(uri);
            }
            Visit::Folder(path) => self.enter(path),
            Visit::Sidebar(page) => self.show_sidebar(page),
        };
        if arrived {
            self.moved(travel, left);
        }
        Task::none()
    }

    fn moved(&mut self, travel: Travel, left: Visit) {
        match travel {
            Travel::Back => self.history.went_back(left),
            Travel::Forward => self.history.went_forward(left),
        }
    }
}

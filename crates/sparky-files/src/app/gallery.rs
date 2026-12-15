use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::Task;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::widget::image::Handle;

use crate::app::message::{GalleryEvent, Message};
use crate::app::state::Files;
use crate::domain::entry::Kind;
use crate::domain::gallery::neighbor;
use crate::domain::thumbnail::{Thumbnail, supported};

static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct Gallery {
    pub path: PathBuf,
    pub request: u64,
    pub image: Option<Handle>,
    pub failed: bool,
}

impl Files {
    pub fn picture_selected(&self) -> bool {
        self.listing.selected().is_some_and(|entry| {
            entry.kind == Kind::File && supported(&self.location.join(&entry.name))
        })
    }

    pub fn open_gallery(&mut self) -> Task<Message> {
        match (self.picture_selected(), self.listing.cursor()) {
            (true, Some(index)) => self.show_picture(index),
            _ => Task::none(),
        }
    }

    pub fn gallery_event(&mut self, event: GalleryEvent) -> Task<Message> {
        match event {
            GalleryEvent::Next => return self.step_gallery(true),
            GalleryEvent::Previous => return self.step_gallery(false),
            GalleryEvent::Close => self.gallery = None,
            GalleryEvent::Ready(request, image) => self.picture_ready(request, image),
        }
        Task::none()
    }

    pub(super) fn modal_key(&mut self, key: &Key) -> Option<Task<Message>> {
        if self.open_with.is_some() {
            self.open_with_key(key);
            return Some(Task::none());
        }
        if self.open_file.is_some() {
            return Some(self.open_file_key(key));
        }
        self.gallery.as_ref()?;
        Some(match key.as_ref() {
            Key::Named(Named::ArrowRight) => self.step_gallery(true),
            Key::Named(Named::ArrowLeft) => self.step_gallery(false),
            _ => Task::none(),
        })
    }

    fn step_gallery(&mut self, forward: bool) -> Task<Message> {
        if self.gallery.is_none() {
            return Task::none();
        }
        let items: Vec<(&str, Kind)> = self
            .listing
            .visible()
            .map(|entry| (entry.name.as_str(), entry.kind))
            .collect();
        let Some(current) = self.listing.cursor() else {
            return Task::none();
        };
        match neighbor(&items, current, forward) {
            Some(index) => self.show_picture(index),
            None => Task::none(),
        }
    }

    fn show_picture(&mut self, index: usize) -> Task<Message> {
        let Some(name) = self.listing.get(index).map(|entry| entry.name.clone()) else {
            return Task::none();
        };
        self.listing.select(index);
        let path = self.location.join(name);
        let request = NEXT.fetch_add(1, Ordering::SeqCst);
        self.gallery = Some(Gallery {
            path: path.clone(),
            request,
            image: None,
            failed: false,
        });
        let source = self.services.pictures.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || source.picture(&path))
                    .await
                    .ok()
                    .flatten()
            },
            move |image| Message::Gallery(GalleryEvent::Ready(request, image)),
        )
    }

    fn picture_ready(&mut self, request: u64, image: Option<Thumbnail>) {
        let Some(gallery) = self
            .gallery
            .as_mut()
            .filter(|gallery| gallery.request == request)
        else {
            return;
        };
        match image {
            Some(image) => {
                gallery.image = Some(Handle::from_rgba(image.width, image.height, image.rgba));
            }
            None => gallery.failed = true,
        }
    }
}

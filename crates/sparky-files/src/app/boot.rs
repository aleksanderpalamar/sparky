use iced::{Size, Task};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sparky_theme::Skin;
use sparky_xdg::UserDirs;

use crate::adapters::archive::TarArchive;
use crate::adapters::bookmark_file::BookmarkFile;
use crate::adapters::checksum::Sha256Hasher;
use crate::adapters::clipboard::WaylandClipboard;
use crate::adapters::compositor_drag::CompositorDrag;
use crate::adapters::disk_trash::DiskTrashes;
use crate::adapters::finder::TreeFinder;
use crate::adapters::gio_listing;
use crate::adapters::habit_file::HabitFile;
use crate::adapters::home_trash::HomeTrash;
use crate::adapters::icons::ThemeIcons;
use crate::adapters::local_disk::LocalDisk;
use crate::adapters::measure::DiskMeasure;
use crate::adapters::permissions::LocalPermissions;
use crate::adapters::portal::dialog::ProcessDialogs;
use crate::adapters::preference_file::{PreferenceFile, Section};
use crate::adapters::sidebar_source::DesktopSidebar;
use crate::adapters::sort_file::SortFile;
use crate::adapters::thumbnail::FileThumbnail;
use crate::adapters::thumbnail_cache::SharedThumbnails;
use crate::adapters::transfer::LocalTransfer;
use crate::adapters::xdg_open::XdgOpen;
use crate::app::message::Message;
use crate::app::state::{Files, Services, Setup};
use crate::domain::launch::{self, Start};
use crate::domain::places::places;
use crate::view::style::{ROW_HEIGHT, WINDOW_HEIGHT, WINDOW_WIDTH, rows_for};

const SEARCH_LIMIT: usize = 5000;

pub fn boot() -> (Files, Task<Message>) {
    let start = launch::opened(
        launch::parse(&env::args().skip(1).collect::<Vec<_>>()),
        Path::is_file,
    );
    let start = match start {
        Start::Extract(item) => Start::Extract(std::path::absolute(&item).unwrap_or(item)),
        other => other,
    };
    let mut files = assemble(folder_of(&start));
    match start {
        Start::Select(items) => files.reveal(&items),
        Start::Properties(item) => {
            let task = files.reveal_properties(&item);
            let (files, ready) = ready(files);
            return (files, Task::batch([task, ready]));
        }
        Start::Extract(item) => {
            files.reveal(std::slice::from_ref(&item));
            let task = files.ask_extract_destination(vec![item]);
            let (files, ready) = ready(files);
            return (files, Task::batch([task, ready]));
        }
        Start::Folder(_) => {}
    }
    ready(files)
}

pub fn assemble(folder: Option<PathBuf>) -> Files {
    let dirs = UserDirs::from_env().unwrap_or_else(|| UserDirs::new("/", None));
    let home = dirs.home();
    let trash =
        HomeTrash::from_env().unwrap_or_else(|| HomeTrash::new(home.join(".local/share/Trash")));
    let setup = Setup {
        start: start_dir(folder, &home),
        places: places(&dirs)
            .into_iter()
            .filter(|place| place.path.is_dir())
            .collect(),
        home,
        skin: Skin::new(sparky_theme::current_palette()),
        rows: rows_for(WINDOW_HEIGHT, ROW_HEIGHT),
    };
    let services = Services {
        disk: Box::new(LocalDisk::new(trash.clone()).with_remote(gio_listing::remote_root())),
        opener: Box::new(XdgOpen),
        icons: Box::new(ThemeIcons::default()),
        volumes: Arc::new(sparky_storage::desktop::system()),
        archiver: Arc::new(TarArchive),
        thumbnails: Arc::new(SharedThumbnails::from_env(FileThumbnail)),
        pictures: Arc::new(FileThumbnail),
        measurer: Arc::new(DiskMeasure),
        hasher: Arc::new(Sha256Hasher),
        permissions: Box::new(LocalPermissions),
        trash: Arc::new(trash.clone()),
        trash_disks: Arc::new(DiskTrashes::new(trash.clone())),
        finder: Arc::new(TreeFinder::new(SEARCH_LIMIT)),
        dragger: Arc::new(CompositorDrag),
        dialogs: Arc::new(ProcessDialogs::new(
            env::current_exe().unwrap_or_else(|_| PathBuf::from("sparky-files")),
        )),
        bookmarks: Arc::new(BookmarkFile::from_env()),
        clipboard: Box::new(WaylandClipboard),
        sidebar: std::sync::Arc::new(DesktopSidebar::from_env()),
        transfer: Arc::new(LocalTransfer::new(
            trash.clone(),
            gio_listing::remote_root(),
        )),
        preferences: Box::new(PreferenceFile::from_env(Section::Manager)),
        sorts: Box::new(SortFile::from_env(Section::Manager)),
        habits: Box::new(HabitFile::from_env()),
    };
    Files::new(setup, services)
}

pub fn ready(mut files: Files) -> (Files, Task<Message>) {
    files.refresh_trashes();
    files.resize(Size::new(WINDOW_WIDTH, WINDOW_HEIGHT));
    let task = Task::batch([
        crate::app::volumes::refresh(&mut files),
        files.request_previews(),
    ]);
    (files, task)
}

fn folder_of(start: &Start) -> Option<PathBuf> {
    match start {
        Start::Folder(folder) => folder.clone(),
        Start::Select(items) => items
            .first()
            .and_then(|item| item.parent())
            .map(Path::to_path_buf),
        Start::Properties(item) | Start::Extract(item) => item.parent().map(Path::to_path_buf),
    }
}

pub fn start_dir(argument: Option<PathBuf>, home: &Path) -> PathBuf {
    argument
        .and_then(|path| std::path::absolute(path).ok())
        .filter(|path| path.is_dir())
        .unwrap_or_else(|| home.to_path_buf())
}

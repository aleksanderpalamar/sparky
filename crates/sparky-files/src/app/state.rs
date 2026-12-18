use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

pub use crate::app::popups::{ContextMenu, OpenFile, OpenWith};
use iced::keyboard::Modifiers;
use iced::{Point, Size};
use sparky_storage::{Operation, Volume};
use sparky_theme::Skin;
use sparky_ui::notice::Notice;
use sparky_ui::viewport::Viewport;

use crate::app::band::Banding;
use crate::app::bookmarks::BookmarkBar;
use crate::app::chooser::Chooser;
use crate::app::drop::Gesture;
use crate::app::gallery::Gallery;
use crate::app::history::Travel;
use crate::app::job_list::Finished;
use crate::app::jobs::Job;
pub use crate::app::mode::Mode;
use crate::app::previews::Previews;
use crate::app::properties::Measure;
use crate::app::search::Search;
pub use crate::app::services::{Services, Setup};
use crate::app::tabs::Tab;
use crate::domain::clip::Clip;
use crate::domain::drop::Override;
use crate::domain::grid::{Layout, ViewMode};
use crate::domain::history::{History, Visit};
use crate::domain::icons::Icons;
use crate::domain::listing::Listing;
use crate::domain::order::Folders;
use crate::domain::places::Place;
use crate::domain::preferences::{Click, Recents};
use crate::domain::properties::Properties;
use crate::domain::scrollbar::Grip;
use crate::domain::sidebar_location::{SidebarItem, SidebarLocation};
use crate::domain::sort_memory::SortMemory;
use crate::domain::tabs::Tabs;
use crate::domain::toast::Toast;
use crate::domain::typing::Typing;
use crate::domain::undo::Journal;
use crate::domain::wheel::Carry;
use crate::domain::zoom::Zooms;
use crate::ports::TrashStore;

pub struct Files {
    pub location: PathBuf,
    pub home: PathBuf,
    pub places: Vec<Place>,
    pub listing: Listing,
    pub viewport: Viewport,
    pub view_mode: ViewMode,
    pub layout: Layout,
    pub size: Size,
    pub icons: Icons,
    pub sidebar_icons: Icons,
    pub sidebar_page: Option<SidebarLocation>,
    pub network_uri: Option<String>,
    pub network_pending: Option<String>,
    pub sidebar_items: Vec<SidebarItem>,
    pub sidebar_cursor: usize,
    pub volumes: Vec<Volume>,
    pub volume_work: Option<Operation>,
    pub volume_error: Option<String>,
    pub stamp: Option<SystemTime>,
    pub mode: Mode,
    pub input: String,
    pub clip: Option<Clip>,
    pub pointer: Point,
    pub grip: Grip,
    pub wheel_carry: Carry,
    pub context: Option<ContextMenu>,
    pub details: Option<Properties>,
    pub open_with: Option<OpenWith>,
    pub open_file: Option<OpenFile>,
    pub archive_work: Option<PathBuf>,
    pub emptying: bool,
    pub jobs: Vec<Job>,
    pub finished: Vec<Finished>,
    pub operations: bool,
    pub search: Option<Search>,
    pub tabs: Tabs<Tab>,
    pub history: History<Visit>,
    pub traveling: Option<(Travel, Visit)>,
    pub gesture: Gesture,
    pub banding: Banding,
    pub held: Override,
    pub keys: Modifiers,
    pub zooms: Zooms,
    pub folders: Folders,
    pub click: Click,
    pub sorts: SortMemory,
    pub typing: Typing,
    pub recents: Recents,
    pub prefix: String,
    pub prefix_at: Option<Instant>,
    pub gallery: Option<Gallery>,
    pub measure: Option<Measure>,
    pub hashing: Option<Measure>,
    pub journal: Journal,
    pub other_trashes: Vec<Arc<dyn TrashStore>>,
    pub previews: Previews,
    pub notice: Option<Notice>,
    pub toast: Option<Toast>,
    pub bookmarks: BookmarkBar,
    pub chooser: Option<Chooser>,
    pub skin: Skin,
    pub services: Services,
}

impl Files {
    pub fn new(setup: Setup, mut services: Services) -> Self {
        let icons = services.icons.load();
        let sidebar_icons = services.icons.load_sidebar();
        let mut files = Self {
            location: setup.start.clone(),
            home: setup.home,
            places: setup.places,
            listing: Listing::default(),
            viewport: Viewport::new(setup.rows),
            view_mode: ViewMode::Grid,
            layout: Layout::new(1, setup.rows),
            size: Size::new(
                crate::view::style::WINDOW_WIDTH,
                crate::view::style::WINDOW_HEIGHT,
            ),
            icons,
            sidebar_icons,
            sidebar_page: None,
            network_uri: None,
            network_pending: None,
            sidebar_items: Vec::new(),
            sidebar_cursor: 0,
            volumes: Vec::new(),
            volume_work: None,
            volume_error: None,
            stamp: None,
            mode: Mode::Browse,
            input: String::new(),
            clip: None,
            pointer: Point::ORIGIN,
            grip: Grip::Idle,
            wheel_carry: Carry::default(),
            context: None,
            details: None,
            open_with: None,
            open_file: None,
            archive_work: None,
            emptying: false,
            jobs: Vec::new(),
            finished: Vec::new(),
            operations: false,
            search: None,
            tabs: Tabs::default(),
            history: History::default(),
            traveling: None,
            gesture: Gesture::Idle,
            banding: Banding::default(),
            held: Override::None,
            keys: Modifiers::empty(),
            zooms: Zooms::default(),
            folders: Folders::First,
            click: Click::Double,
            sorts: SortMemory::default(),
            typing: Typing::Shortcuts,
            recents: Recents::Shown,
            prefix: String::new(),
            prefix_at: None,
            gallery: None,
            measure: None,
            hashing: None,
            journal: Journal::default(),
            other_trashes: Vec::new(),
            previews: Previews::default(),
            notice: None,
            toast: None,
            bookmarks: BookmarkBar::default(),
            chooser: None,
            skin: setup.skin,
            services,
        };
        files.apply_preferences();
        files.load_sorts();
        files.go(setup.start);
        files.reload_bookmarks();
        files
    }
}

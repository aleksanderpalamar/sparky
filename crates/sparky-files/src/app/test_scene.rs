use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use sparky_theme::Skin;
use tempfile::TempDir;

use super::test_dialogs::JanelaFalsa;
use super::test_opener::Abertos;
use super::test_sources::{
    AreaFalsa, ArquivosComprimidos, ArrastoFalso, NoDiskTrashes, NoIcons, NoVolumes,
};
use crate::adapters::bookmark_file::BookmarkFile;
use crate::adapters::checksum::Sha256Hasher;
use crate::adapters::finder::TreeFinder;
use crate::adapters::habit_file::HabitFile;
use crate::adapters::home_trash::HomeTrash;
use crate::adapters::local_disk::LocalDisk;
use crate::adapters::measure::DiskMeasure;
use crate::adapters::permissions::LocalPermissions;
use crate::adapters::preference_file::{PreferenceFile, Section};
use crate::adapters::sidebar_source::DesktopSidebar;
use crate::adapters::sort_file::SortFile;
use crate::adapters::thumbnail::FileThumbnail;
use crate::adapters::transfer::LocalTransfer;
use crate::app::message::Message;
use crate::app::state::{Files, Services, Setup};
use crate::app::update::update;
use crate::domain::application::Remember;

pub struct Cena {
    pub dir: TempDir,
    pub files: Files,
    pub area: AreaFalsa,
    pub arrastos: ArrastoFalso,
    pub janela: JanelaFalsa,
    abertos: Abertos,
}

impl Cena {
    pub fn nova() -> Self {
        let Ok(dir) = tempfile::tempdir() else {
            panic!("sem pasta temporária")
        };
        let work = dir.path().join("work");
        let preparado = fs::create_dir_all(work.join("Fotos"))
            .and_then(|()| fs::write(work.join("a.txt"), "oi"));
        assert!(preparado.is_ok());
        let abertos = Abertos::default();
        let area = AreaFalsa::default();
        let arrastos = ArrastoFalso::default();
        let janela = JanelaFalsa::default();
        Self {
            files: Files::new(
                preparo(dir.path()),
                servicos(dir.path(), &abertos, &area, &arrastos, &janela),
            ),
            dir,
            area,
            arrastos,
            janela,
            abertos,
        }
    }

    pub fn reaberta(&self) -> Files {
        let servicos = servicos(
            self.dir.path(),
            &self.abertos,
            &self.area,
            &self.arrastos,
            &self.janela,
        );
        Files::new(preparo(self.dir.path()), servicos)
    }

    pub fn tecla(&mut self, texto: &str) {
        let _ = update(
            &mut self.files,
            Message::Key(Key::Character(texto.into()), Modifiers::empty()),
        );
    }

    pub fn nomeada(&mut self, named: Named) {
        let _ = update(
            &mut self.files,
            Message::Key(Key::Named(named), Modifiers::empty()),
        );
    }

    pub fn mandar(&mut self, message: Message) {
        let _ = update(&mut self.files, message);
    }

    pub fn concluir(&mut self, message: Message) {
        let task = update(&mut self.files, message);
        super::test_tasks::concluir(&mut self.files, task, 1000);
    }

    pub fn tecla_concluida(&mut self, texto: &str) {
        self.concluir(Message::Key(
            Key::Character(texto.into()),
            Modifiers::empty(),
        ));
    }

    pub fn work(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    pub fn selecionado(&self) -> Option<String> {
        self.files
            .listing
            .selected()
            .map(|entry| entry.name.clone())
    }

    pub fn escolhas(&self) -> Vec<(String, Remember)> {
        self.abertos.1.borrow().clone()
    }

    pub fn sem_aplicativo(&self) {
        self.abertos.4.set(true);
    }

    pub fn abertos(&self) -> Vec<PathBuf> {
        self.abertos.0.borrow().clone()
    }

    pub fn terminais(&self) -> Vec<PathBuf> {
        self.abertos.3.borrow().clone()
    }

    pub fn executados(&self) -> Vec<PathBuf> {
        self.abertos.5.borrow().clone()
    }

    pub fn janelas(&self) -> Vec<PathBuf> {
        self.abertos.2.borrow().clone()
    }
}

fn servicos(
    dir: &Path,
    abertos: &Abertos,
    area: &AreaFalsa,
    arrastos: &ArrastoFalso,
    janela: &JanelaFalsa,
) -> Services {
    let trash = HomeTrash::new(dir.join("Trash"));
    Services {
        disk: Box::new(LocalDisk::new(trash.clone())),
        opener: Box::new(abertos.clone()),
        icons: Box::new(NoIcons),
        volumes: Arc::new(NoVolumes),
        archiver: Arc::new(ArquivosComprimidos),
        thumbnails: Arc::new(FileThumbnail),
        pictures: Arc::new(FileThumbnail),
        measurer: Arc::new(DiskMeasure),
        hasher: Arc::new(Sha256Hasher),
        permissions: Box::new(LocalPermissions),
        trash: Arc::new(trash.clone()),
        trash_disks: Arc::new(NoDiskTrashes),
        finder: Arc::new(TreeFinder::new(100)),
        dragger: Arc::new(arrastos.clone()),
        dialogs: Arc::new(janela.clone()),
        bookmarks: Arc::new(BookmarkFile::new(dir.join("config/sparky/bookmarks"))),
        clipboard: Box::new(area.clone()),
        sidebar: Arc::new(DesktopSidebar::new(dir.join("data"))),
        transfer: Arc::new(LocalTransfer::new(trash.clone(), None)),
        preferences: Box::new(PreferenceFile::new(
            dir.join("config/sparky/files.toml"),
            Section::Manager,
        )),
        sorts: Box::new(SortFile::new(dir.join("state/sparky/files-sort"))),
        habits: Box::new(HabitFile::new(dir.join("state/sparky/files-open"))),
    }
}

fn preparo(dir: &Path) -> Setup {
    Setup {
        start: dir.join("work"),
        home: dir.to_path_buf(),
        places: Vec::new(),
        skin: Skin::default(),
        rows: 10,
    }
}

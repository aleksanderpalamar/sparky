use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::domain::application::{AppChoices, Application, Opening, Remember};
use crate::ports::Opener;

pub type Escolhas = Rc<RefCell<Vec<(String, Remember)>>>;

#[derive(Clone, Default)]
pub struct Abertos(
    pub Rc<RefCell<Vec<PathBuf>>>,
    pub Escolhas,
    pub Rc<RefCell<Vec<PathBuf>>>,
    pub Rc<RefCell<Vec<PathBuf>>>,
    pub Rc<Cell<bool>>,
    pub Rc<RefCell<Vec<PathBuf>>>,
);

fn aplicativo(id: &str, name: &str) -> Application {
    Application {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: None,
    }
}

impl Opener for Abertos {
    fn kind(&self, _path: &Path) -> String {
        "text/plain".to_owned()
    }

    fn open(&self, path: &Path) -> io::Result<Opening> {
        if self.4.get() {
            return Ok(Opening::NoApplication);
        }
        self.0.borrow_mut().push(path.to_path_buf());
        Ok(Opening::Started)
    }

    fn applications(&self, _path: &Path) -> AppChoices {
        AppChoices {
            kind: "Texto".to_owned(),
            preferred: (!self.4.get()).then(|| "teste.desktop".to_owned()),
            recommended: vec![aplicativo("teste.desktop", "Teste")],
            others: vec![aplicativo("outro.desktop", "Outro Editor")],
        }
    }

    fn open_with(&self, path: &Path, id: &str, remember: Remember) -> io::Result<()> {
        self.1.borrow_mut().push((id.to_owned(), remember));
        self.0.borrow_mut().push(path.to_path_buf());
        Ok(())
    }

    fn email(&self, paths: &[PathBuf]) -> io::Result<()> {
        self.0.borrow_mut().extend(paths.iter().cloned());
        Ok(())
    }

    fn new_window(&self, folder: &Path) -> io::Result<()> {
        self.2.borrow_mut().push(folder.to_path_buf());
        Ok(())
    }

    fn open_terminal(&self, folder: &Path) -> io::Result<()> {
        self.3.borrow_mut().push(folder.to_path_buf());
        Ok(())
    }

    fn run(&self, program: &Path) -> io::Result<()> {
        self.5.borrow_mut().push(program.to_path_buf());
        Ok(())
    }
}

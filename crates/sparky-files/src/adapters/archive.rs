use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use crate::adapters::extract;
use crate::domain::archive::{Extraction, Packing, packing};
use crate::domain::transfer::{Pace, Progress};
use crate::ports::Archiver;

pub struct TarArchive;

impl Archiver for TarArchive {
    fn extract(
        &self,
        archive: &Path,
        into: &Path,
        passphrase: Option<&str>,
        advance: &mut dyn FnMut(Progress) -> Pace,
    ) -> io::Result<Extraction> {
        extract::extract(archive, into, passphrase, advance)
    }

    fn create(&self, paths: &[PathBuf], target: &Path) -> io::Result<()> {
        let source_dir = paths
            .first()
            .and_then(|path| path.parent())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "nenhum item selecionado")
            })?;
        let names: Vec<_> = paths
            .iter()
            .map(|path| {
                let name = path.strip_prefix(source_dir).map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        crate::i18n::text("archive-different-sources"),
                    )
                })?;
                if name.components().count() != 1
                    || !matches!(name.components().next(), Some(Component::Normal(_)))
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        crate::i18n::text("archive-invalid-source"),
                    ));
                }
                Ok(name.to_path_buf())
            })
            .collect::<io::Result<_>>()?;
        let target_dir = target.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                crate::i18n::text("archive-invalid-target"),
            )
        })?;
        let temporary = tempfile::NamedTempFile::new_in(target_dir)?;
        let name = target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        let mut command = match name.as_deref().and_then(packing) {
            Some(Packing::Zip) => {
                let mut command = Command::new("bsdtar");
                command.args(["--format", "zip", "-cf"]);
                command
            }
            Some(Packing::TarGz) | None => {
                let mut command = Command::new("tar");
                command.arg("-czf");
                command
            }
        };
        let result = command
            .arg(temporary.path())
            .arg("-C")
            .arg(source_dir)
            .arg("--")
            .args(&names)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        if !result.success() {
            return Err(io::Error::other(crate::i18n::text("archive-failed")));
        }
        temporary
            .persist_noclobber(target)
            .map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::TarArchive;
    use crate::domain::transfer::Pace;
    use crate::ports::Archiver;
    use std::fs;
    use std::process::Command;

    #[test]
    fn zip_vai_e_volta_com_o_mesmo_conteudo() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Pasta");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("dado.txt"), "oi").unwrap();
        let archive = root.path().join("itens.zip");
        TarArchive
            .create(std::slice::from_ref(&folder), &archive)
            .unwrap();
        let mut head = [0u8; 2];
        let mut file = fs::File::open(&archive).unwrap();
        std::io::Read::read_exact(&mut file, &mut head).unwrap();
        assert_eq!(&head, b"PK");
        fs::remove_dir_all(&folder).unwrap();
        let back = root.path().join("volta");
        fs::create_dir(&back).unwrap();
        let done = TarArchive
            .extract(&archive, &back, None, &mut |_| Pace::Go)
            .unwrap();
        let crate::domain::archive::Extraction::Done(path) = done else {
            panic!("a extração deveria terminar")
        };
        assert_eq!(fs::read_to_string(path.join("dado.txt")).unwrap(), "oi");
    }

    #[test]
    fn compacta_pasta_e_arquivo_sem_sobrescrever_destino() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Pasta");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("dado.txt"), "oi").unwrap();
        let file = root.path().join("outro.txt");
        fs::write(&file, "olá").unwrap();
        let archive = root.path().join("itens.tar.gz");
        TarArchive.create(&[folder, file], &archive).unwrap();
        let listing = Command::new("tar")
            .arg("-tzf")
            .arg(&archive)
            .output()
            .unwrap();
        assert!(listing.status.success());
        let names = String::from_utf8(listing.stdout).unwrap();
        assert!(names.contains("Pasta/dado.txt"));
        assert!(names.contains("outro.txt"));
        assert!(
            TarArchive
                .create(&[root.path().join("outro.txt")], &archive)
                .is_err()
        );
    }
}

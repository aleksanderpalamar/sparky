use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::ports::Hasher;

const BUFFER: usize = 64 * 1024;

pub struct Sha256Hasher;

impl Hasher for Sha256Hasher {
    fn sha256(&self, path: &Path, cancel: &AtomicBool) -> io::Result<String> {
        if !fs::metadata(path)?.is_file() {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let mut file = File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; BUFFER];
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(buffer.get(..read).unwrap_or_default());
        }
        Ok(hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::AtomicBool;

    use super::Sha256Hasher;
    use crate::ports::Hasher;

    #[test]
    fn calcula_o_sha256_conhecido_e_respeita_o_cancelamento() {
        let Ok(dir) = tempfile::tempdir() else {
            panic!("sem pasta temporaria")
        };
        let arquivo = dir.path().join("abc.txt");
        assert!(fs::write(&arquivo, "abc").is_ok());
        let soma = Sha256Hasher.sha256(&arquivo, &AtomicBool::new(false));
        assert_eq!(
            soma.ok().as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert!(
            Sha256Hasher
                .sha256(&arquivo, &AtomicBool::new(true))
                .is_err()
        );
        assert!(
            Sha256Hasher
                .sha256(&dir.path().join("nada"), &AtomicBool::new(false))
                .is_err()
        );
    }
}

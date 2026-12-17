use std::path::Path;

use crate::adapters::zip_encryption::encrypted;

const PASSPHRASE_ERRORS: [&str; 3] = [
    ": Incorrect passphrase",
    ": Passphrase required for this entry",
    ": Too many incorrect passphrases",
];
const UNREADABLE_ERRORS: [&str; 4] = [
    ": ZIP decompression failed (",
    ": ZIP bad CRC: ",
    ": ZIP uncompressed data is ",
    ": ZIP compressed data is wrong size (",
];

pub(super) fn refused(message: &str, archive: &Path) -> bool {
    locked(message) || (unreadable(message) && encrypted(archive).unwrap_or(false))
}

pub(super) fn locked(message: &str) -> bool {
    mentions(message, &PASSPHRASE_ERRORS)
}

fn unreadable(message: &str) -> bool {
    mentions(message, &UNREADABLE_ERRORS)
}

fn mentions(message: &str, errors: &[&str]) -> bool {
    errors.iter().any(|error| message.contains(error))
}

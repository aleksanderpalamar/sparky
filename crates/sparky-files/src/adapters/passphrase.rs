const PASSPHRASE_ERRORS: [&str; 3] = [
    ": Incorrect passphrase",
    ": Passphrase required for this entry",
    ": Too many incorrect passphrases",
];

pub(super) fn locked(message: &str) -> bool {
    PASSPHRASE_ERRORS
        .iter()
        .any(|error| message.contains(error))
}

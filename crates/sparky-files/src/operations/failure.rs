use std::fmt;
use std::io;

use crate::i18n;

#[derive(Debug)]
pub enum Failure {
    InvalidName,
    AlreadyExists(String),
    IntoItself(String),
    Io { name: String, source: io::Error },
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::InvalidName => write!(formatter, "{}", i18n::text("invalid-name")),
            Failure::AlreadyExists(name) => {
                write!(
                    formatter,
                    "{}",
                    i18n::with("item-exists", "name", name.clone())
                )
            }
            Failure::IntoItself(name) => {
                write!(
                    formatter,
                    "{}",
                    i18n::with("into-itself", "name", name.clone())
                )
            }
            Failure::Io { name, source } => write!(formatter, "{name}: {source}"),
        }
    }
}

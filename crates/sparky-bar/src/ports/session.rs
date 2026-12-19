use sparky_ipc::{Client, IpcError, Reply, Request, SessionAction};

pub trait Session: Send + Sync {
    fn ask(&self, action: SessionAction) -> Result<(), IpcError>;
}

pub struct SparkySession;

impl Session for SparkySession {
    fn ask(&self, action: SessionAction) -> Result<(), IpcError> {
        match Client::from_env()?.request(&Request::Session { action })? {
            Reply::Error { message } => Err(IpcError::Malformed(message)),
            _ => Ok(()),
        }
    }
}

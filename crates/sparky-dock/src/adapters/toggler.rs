use std::time::Duration;

use sparky_ipc::{Client, GlassRect, Reply, Request, Toggle, socket};

use crate::app::surfaces::DOCK;
use crate::ports::Toggler;

const TIMEOUT: Duration = Duration::from_secs(1);

pub struct SparkyToggler;

impl Toggler for SparkyToggler {
    fn toggle(&self, windows: Vec<u64>, icon: GlassRect) -> Result<Toggle, String> {
        let path = socket::from_env().ok_or("sem o socket do sparky")?;
        let mut client =
            Client::connect_with_timeout(&path, TIMEOUT).map_err(|error| error.to_string())?;
        let request = Request::Toggle {
            windows,
            namespace: DOCK.to_owned(),
            icon,
        };
        match client
            .request(&request)
            .map_err(|error| error.to_string())?
        {
            Reply::Toggled { outcome } => Ok(outcome),
            Reply::Error { message } => Err(message),
            other => Err(format!("resposta inesperada: {other:?}")),
        }
    }
}

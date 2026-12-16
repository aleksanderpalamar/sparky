use sparky_ipc::{Client, IpcError, Reply, Request};

use crate::domain::monitor::{Monitor, monitors};

pub trait Outputs: Send + Sync {
    fn list(&self) -> Vec<Monitor>;
}

pub struct SparkyOutputs;

impl Outputs for SparkyOutputs {
    fn list(&self) -> Vec<Monitor> {
        let names = match ask(Request::Outputs) {
            Ok(Reply::Outputs { outputs }) => {
                outputs.into_iter().map(|output| output.name).collect()
            }
            _ => return Vec::new(),
        };
        let workspaces = match ask(Request::Workspaces) {
            Ok(Reply::Workspaces { workspaces }) => workspaces,
            _ => Vec::new(),
        };
        let windows = match ask(Request::Windows) {
            Ok(Reply::Windows { windows }) => windows,
            _ => Vec::new(),
        };
        monitors(names, &workspaces, &windows)
    }
}

fn ask(request: Request) -> Result<Reply, IpcError> {
    Client::from_env()?.request(&request)
}

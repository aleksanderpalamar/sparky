use sparky_ipc::{Client, Reply, Request};

pub trait Outputs: Send + Sync {
    fn names(&self) -> Vec<String>;
}

pub struct SparkyOutputs;

impl Outputs for SparkyOutputs {
    fn names(&self) -> Vec<String> {
        let reply = Client::from_env().and_then(|mut client| client.request(&Request::Outputs));
        match reply {
            Ok(Reply::Outputs { outputs }) => {
                outputs.into_iter().map(|output| output.name).collect()
            }
            _ => Vec::new(),
        }
    }
}

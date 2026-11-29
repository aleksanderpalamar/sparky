use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::domain::choice::{Outcome, Request};
use crate::ports::chooser::{Closer, Dialogs, Shown};

#[derive(Clone)]
pub struct JanelaFalsa {
    resposta: Arc<Mutex<Shown>>,
    pedidos: Arc<Mutex<Vec<Request>>>,
}

impl Default for JanelaFalsa {
    fn default() -> Self {
        Self {
            resposta: Arc::new(Mutex::new(Shown::Cancelled)),
            pedidos: Arc::default(),
        }
    }
}

impl JanelaFalsa {
    pub fn escolher(&self, pasta: PathBuf) {
        self.responder(Shown::Chosen(Outcome {
            paths: vec![pasta],
            filter: None,
        }));
    }

    pub fn responder(&self, resposta: Shown) {
        if let Ok(mut atual) = self.resposta.lock() {
            *atual = resposta;
        }
    }

    pub fn pedidos(&self) -> Vec<Request> {
        self.pedidos
            .lock()
            .map(|pedidos| pedidos.clone())
            .unwrap_or_default()
    }
}

impl Dialogs for JanelaFalsa {
    fn show(&self, request: &Request, _closer: &Closer) -> Shown {
        if let Ok(mut pedidos) = self.pedidos.lock() {
            pedidos.push(request.clone());
        }
        self.resposta
            .lock()
            .map(|resposta| resposta.clone())
            .unwrap_or(Shown::Failed)
    }
}

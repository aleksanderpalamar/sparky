use std::error::Error;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
use x11rb::rust_connection::RustConnection;

use super::initial::{InitialState, opens_fullscreen};

const STATE: &[u8] = b"_NET_WM_STATE";
const FULLSCREEN: &[u8] = b"_NET_WM_STATE_FULLSCREEN";
const MOST_STATES: u32 = 32;

pub struct X11InitialState {
    conn: RustConnection,
    state: u32,
    fullscreen: u32,
}

impl X11InitialState {
    pub fn connect(display: u32) -> Result<Self, Box<dyn Error>> {
        let (conn, _) = x11rb::connect(Some(&format!(":{display}")))?;
        let state = conn.intern_atom(false, STATE)?.reply()?.atom;
        let fullscreen = conn.intern_atom(false, FULLSCREEN)?.reply()?.atom;
        conn.flush()?;
        Ok(Self {
            conn,
            state,
            fullscreen,
        })
    }

    fn states(&self, window: u32) -> Result<Vec<u32>, Box<dyn Error>> {
        let reply = self
            .conn
            .get_property(false, window, self.state, AtomEnum::ATOM, 0, MOST_STATES)?
            .reply()?;
        Ok(reply.value32().map(Iterator::collect).unwrap_or_default())
    }
}

impl InitialState for X11InitialState {
    fn fullscreen(&self, window: u32) -> bool {
        match self.states(window) {
            Ok(states) => opens_fullscreen(&states, self.fullscreen),
            Err(error) => {
                tracing::warn!("estado inicial da janela X11 {window} ilegível: {error}");
                false
            }
        }
    }
}

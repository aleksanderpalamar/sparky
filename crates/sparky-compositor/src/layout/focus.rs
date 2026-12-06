use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::desktop::layer_map_for_output;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::shell::wlr_layer::{KeyboardInteractivity, Layer};

use crate::focus::KeyboardFocus;
use crate::state::Sparky;
use crate::windows::surface::focus_target;

impl Sparky {
    pub fn update_keyboard_focus(&mut self) {
        self.dismiss_hidden();
        let target = match self.lock.is_locked() {
            true => self.lock_surface(),
            false => self
                .exclusive_layer()
                .or_else(|| self.held_popup())
                .or_else(|| self.focused_surface()),
        };
        self.announce_active_window(target.as_ref());
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        if keyboard.current_focus() != target {
            keyboard.set_focus(self, target, SERIAL_COUNTER.next_serial());
        }
    }

    fn lock_surface(&self) -> Option<KeyboardFocus> {
        let focused = self
            .desktop
            .focused_monitor()
            .map(|monitor| monitor.name.clone());
        let output = focused
            .into_iter()
            .chain(self.space.outputs().map(|output| output.name()));
        output
            .filter_map(|name| self.lock.surface_on(&name))
            .map(|surface| KeyboardFocus::Surface(surface.wl_surface().clone()))
            .next()
    }

    fn focused_surface(&self) -> Option<KeyboardFocus> {
        let id = self.desktop.focused_window()?;
        self.windows.get(id).map(focus_target)
    }

    pub(crate) fn exclusive_layer(&self) -> Option<KeyboardFocus> {
        let focused = self
            .desktop
            .focused_monitor()
            .map(|monitor| monitor.name.clone());
        let mut outputs: Vec<_> = self.space.outputs().cloned().collect();
        outputs.sort_by_key(|output| Some(output.name()) != focused);
        outputs.iter().find_map(|output| {
            let map = layer_map_for_output(output);
            let layers = map
                .layers()
                .map(|layer| {
                    let state = layer.cached_state();
                    (
                        state.layer,
                        state.keyboard_interactivity,
                        content(layer.wl_surface()),
                        layer.wl_surface().clone(),
                    )
                })
                .collect();
            newest_exclusive(layers).map(KeyboardFocus::Surface)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Content {
    Drawn,
    Blank,
}

fn content(surface: &WlSurface) -> Content {
    let drawn = with_renderer_surface_state(surface, |state| state.buffer().is_some());
    match drawn {
        Some(true) => Content::Drawn,
        Some(false) | None => Content::Blank,
    }
}

fn newest_exclusive<T>(layers: Vec<(Layer, KeyboardInteractivity, Content, T)>) -> Option<T> {
    layers
        .into_iter()
        .enumerate()
        .filter(|(_, (_, interactivity, content, _))| {
            *interactivity == KeyboardInteractivity::Exclusive && *content == Content::Drawn
        })
        .filter_map(|(order, (layer, _, _, item))| Some(((rank(layer)?, order), item)))
        .max_by_key(|(key, _)| *key)
        .map(|(_, item)| item)
}

fn rank(layer: Layer) -> Option<u8> {
    match layer {
        Layer::Overlay => Some(1),
        Layer::Top => Some(0),
        Layer::Background | Layer::Bottom => None,
    }
}

#[cfg(test)]
mod tests {
    use smithay::wayland::shell::wlr_layer::{KeyboardInteractivity, Layer};

    use super::{Content, newest_exclusive};

    const EXCLUSIVE: KeyboardInteractivity = KeyboardInteractivity::Exclusive;
    const DRAWN: Content = Content::Drawn;

    #[test]
    fn a_camada_exclusiva_mais_nova_recebe_o_teclado() {
        let layers = vec![
            (Layer::Overlay, EXCLUSIVE, DRAWN, "painel"),
            (Layer::Overlay, EXCLUSIVE, DRAWN, "captura"),
        ];
        assert_eq!(newest_exclusive(layers), Some("captura"));
    }

    #[test]
    fn overlay_vence_top_e_camadas_sem_exclusividade_sao_ignoradas() {
        let layers = vec![
            (Layer::Overlay, EXCLUSIVE, DRAWN, "painel"),
            (Layer::Top, EXCLUSIVE, DRAWN, "barra"),
            (
                Layer::Overlay,
                KeyboardInteractivity::OnDemand,
                DRAWN,
                "aviso",
            ),
            (Layer::Background, EXCLUSIVE, DRAWN, "fundo"),
        ];
        assert_eq!(newest_exclusive(layers), Some("painel"));
        let layers = vec![
            (Layer::Top, EXCLUSIVE, DRAWN, "barra"),
            (Layer::Bottom, EXCLUSIVE, DRAWN, "dock"),
        ];
        assert_eq!(newest_exclusive(layers), Some("barra"));
        assert_eq!(
            newest_exclusive(vec![(Layer::Top, KeyboardInteractivity::None, DRAWN, "x")]),
            None
        );
    }

    #[test]
    fn camada_exclusiva_que_nunca_desenhou_nao_prende_o_teclado() {
        let layers = vec![
            (Layer::Top, EXCLUSIVE, DRAWN, "painel"),
            (Layer::Overlay, EXCLUSIVE, Content::Blank, "aviso travado"),
        ];
        assert_eq!(newest_exclusive(layers), Some("painel"));
        assert_eq!(
            newest_exclusive(vec![(Layer::Overlay, EXCLUSIVE, Content::Blank, "x")]),
            None
        );
    }
}

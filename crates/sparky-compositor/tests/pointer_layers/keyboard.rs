use wayland_client::protocol::wl_surface::WlSurface;

use super::client::Client;
use super::events::{layer_shell, layer_surface};
use super::fixture::Error;
use super::roundtrip::wait;
use super::surfaces::buffer;

impl Client {
    fn blank_dialog(&mut self) -> Result<(WlSurface, (u32, u32)), Error> {
        let qh = self.queue.handle();
        let surface = self.compositor.create_surface(&qh, ());
        let role = self.layers.get_layer_surface(
            &surface,
            None,
            layer_shell::Layer::Overlay,
            "sparky-teste-dialogo".into(),
            &qh,
            (),
        );
        role.set_size(200, 100);
        role.set_keyboard_interactivity(layer_surface::KeyboardInteractivity::Exclusive);
        surface.commit();
        let before = self.events.layer_sizes.len();
        wait(
            &mut self.queue,
            &mut self.events,
            |events| events.layer_sizes.len() > before,
            "dialogo sem configure",
        )?;
        let size = self
            .events
            .layer_sizes
            .last()
            .copied()
            .unwrap_or((200, 100));
        self.queue.roundtrip(&mut self.events)?;
        Ok((surface, size))
    }

    fn draw(&mut self, surface: &WlSurface, (width, height): (u32, u32)) -> Result<(), Error> {
        let qh = self.queue.handle();
        surface.attach(Some(&buffer(&self.shm, &qh, width, height)?), 0, 0);
        surface.commit();
        self.queue.roundtrip(&mut self.events)?;
        self.queue.roundtrip(&mut self.events)?;
        Ok(())
    }
}

#[test]
fn dialogo_exclusivo_que_nunca_desenhou_nao_prende_o_teclado() -> Result<(), Error> {
    let mut client = Client::connect("one")?;
    client.send("fullscreen")?;
    assert_eq!(client.events.keyboard.as_ref(), Some(&client.window));
    let (dialog, size) = client.blank_dialog()?;
    assert_eq!(client.events.keyboard.as_ref(), Some(&client.window));
    client.draw(&dialog, size)?;
    assert_eq!(client.events.keyboard.as_ref(), Some(&dialog));
    Ok(())
}

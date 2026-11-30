use wayland_client::WEnum;

use super::client::Client;
use super::events::{frame, manager};
use super::fixture::Error;

#[test]
fn destruir_sessao_preserva_o_quadro_criado() -> Result<(), Error> {
    let mut client = Client::connect("")?;
    let frame = client.frame();
    client.session.destroy();
    frame.attach_buffer(&client.shm_buffer()?);
    frame.capture();
    client.roundtrip()?;
    assert_eq!(
        client.events.failures,
        [WEnum::Value(frame::FailureReason::BufferConstraints)]
    );
    Ok(())
}

#[test]
fn destruir_fonte_nao_invalida_a_sessao() -> Result<(), Error> {
    let mut client = Client::connect("")?;
    client.source.destroy();
    let _frame = client.frame();
    client.roundtrip()?;
    Ok(())
}

#[test]
fn limita_sessoes_ativas_e_recupera_apos_destruicao() -> Result<(), Error> {
    let mut client = Client::connect("")?;
    let qh = client.queue.handle();
    let sessions: Vec<_> = (0..16)
        .map(|_| {
            client
                .manager
                .create_session(&client.source, manager::Options::empty(), &qh, ())
        })
        .collect();
    client.roundtrip()?;
    assert_eq!(client.events.done, 16);
    assert_eq!(client.events.stopped, 1);
    sessions[0].destroy();
    let _next = client
        .manager
        .create_session(&client.source, manager::Options::empty(), &qh, ());
    client.roundtrip()?;
    assert_eq!(client.events.done, 17);
    Ok(())
}

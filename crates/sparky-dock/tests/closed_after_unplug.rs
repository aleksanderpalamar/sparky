#[path = "unplug/app.rs"]
mod app;
#[path = "../../sparky-compositor/tests/support/compositor.rs"]
mod compositor;
#[path = "unplug/fixture.rs"]
mod fixture;
#[path = "../../sparky-compositor/tests/support/ready.rs"]
mod ready;
#[path = "../../sparky-compositor/tests/support/server.rs"]
mod server;
#[path = "unplug/session.rs"]
mod session;

use session::Session;

#[test]
fn janela_da_camada_recebe_um_fechamento_quando_o_monitor_some() -> Result<(), server::Error> {
    let mut session = Session::start()?;
    session.wait_for("opened")?;
    session.send("unplug")?;
    session.settle();
    assert_eq!(session.count("closed"), 1);
    Ok(())
}

#[path = "unplug/app.rs"]
mod app;
#[path = "../../sparky-compositor/tests/support/compositor.rs"]
mod compositor;
#[path = "unplug/fixture.rs"]
mod fixture;
#[path = "unplug/protocol.rs"]
mod protocol;
#[path = "../../sparky-compositor/tests/support/ready.rs"]
mod ready;
#[path = "../../sparky-compositor/tests/support/server.rs"]
mod server;
#[path = "unplug/session.rs"]
mod session;

use session::Session;

#[test]
fn janela_da_camada_recebe_um_fechamento_quando_o_monitor_some() -> Result<(), server::Error> {
    let mut session = Session::start("one", "dock")?;
    session.wait_for("opened:dock", 1)?;
    session.send("unplug")?;
    session.settle();
    assert_eq!(session.count("closed:dock"), 1);
    Ok(())
}

#[test]
fn fechamento_sem_remover_o_monitor_chega_uma_vez() -> Result<(), server::Error> {
    let mut session = Session::start("one", "dock")?;
    session.wait_for("opened:dock", 1)?;
    session.send("close")?;
    session.settle();
    assert_eq!(session.count("closed:dock"), 1);
    Ok(())
}

#[test]
fn janela_em_outro_monitor_continua_aberta() -> Result<(), server::Error> {
    let mut session = Session::start("two", "A,B")?;
    session.wait_for("opened:A", 1)?;
    session.wait_for("opened:B", 1)?;
    session.send("unplug")?;
    session.settle();
    assert_eq!(session.count("closed:A"), 1);
    assert_eq!(session.count("closed:B"), 0);
    Ok(())
}

#[test]
fn monitor_de_volta_recebe_uma_superficie_nova_desenhada() -> Result<(), server::Error> {
    let mut session = Session::start("one", "dock")?;
    session.wait_for("opened:dock", 1)?;
    session.send("unplug")?;
    session.wait_for("closed:dock", 1)?;
    session.send("plug")?;
    session.reopen()?;
    session.wait_for("opened:dock", 2)?;
    session.settle();
    assert_eq!(session.count("closed:dock"), 1);
    let surfaces = protocol::layer_surfaces(&session.protocol());
    assert_eq!(surfaces.len(), 2);
    assert!(surfaces[0].closed);
    assert!(!surfaces[1].closed);
    assert!(surfaces[1].acknowledged && surfaces[1].drawn);
    Ok(())
}

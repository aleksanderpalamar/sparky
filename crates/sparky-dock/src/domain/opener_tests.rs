use super::app::Launch;
use super::opener::launch;

#[test]
fn o_lancador_roda_o_comando_configurado_pelo_shell() {
    assert_eq!(
        launch("sparky-launcher --grid"),
        Launch {
            arguments: vec![
                "sh".to_owned(),
                "-c".to_owned(),
                "sparky-launcher --grid".to_owned()
            ],
            terminal: false,
        }
    );
}

use super::agent_engine::Engine;
use super::agents::{Agent, AgentId};

fn nome(model: &str, effort: Option<&str>) -> String {
    Engine {
        model: model.to_owned(),
        effort: effort.map(str::to_owned),
    }
    .label()
}

#[test]
fn modelo_e_effort_ficam_legiveis() {
    assert_eq!(nome("claude-opus-5-5", Some("medium")), "Opus 5.5 - Medium");
    assert_eq!(
        nome("gpt-6.3-astra", Some("medium")),
        "GPT-6.3 Astra - Medium"
    );
    assert_eq!(
        nome("gpt-5.1-codex-max", Some("xhigh")),
        "GPT-5.1 Codex Max - XHigh"
    );
}

#[test]
fn data_da_versao_some_e_modelo_desconhecido_aparece_como_veio() {
    assert_eq!(nome("claude-haiku-4-5-20251001", None), "Haiku 4.5");
    assert_eq!(nome("claude-sonnet-5", None), "Sonnet 5");
    assert_eq!(nome("o4-mini", Some("")), "o4-mini");
}

#[test]
fn o_titulo_do_agente_junta_nome_e_modelo() {
    let mut agent = Agent {
        id: AgentId::Claude,
        name: "Claude Code".to_owned(),
        engine: None,
        tokens_today: None,
        running: false,
        quotas: Vec::new(),
    };
    assert_eq!(agent.title(), "Claude Code");
    agent.engine = Some(Engine {
        model: "claude-opus-5-5".to_owned(),
        effort: Some("medium".to_owned()),
    });
    assert_eq!(agent.title(), "Claude Code (Opus 5.5 - Medium)");
}

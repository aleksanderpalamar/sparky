use super::agents::{Agent, AgentId, Period, Quota, Snapshot};
use super::quota_alert::{Alert, alert};

fn quota(period: Period, used_percent: u8) -> Quota {
    Quota {
        period,
        used_percent,
        resets_at: None,
    }
}

fn agent(id: AgentId, quotas: Vec<Quota>) -> Agent {
    Agent {
        id,
        name: String::new(),
        engine: None,
        tokens_today: None,
        running: false,
        quotas,
    }
}

fn snapshot(agents: Vec<Agent>) -> Snapshot {
    Snapshot {
        agents,
        local_error: None,
    }
}

#[test]
fn sem_limites_conhecidos_fica_normal() {
    assert_eq!(alert(&Snapshot::default()), Alert::Normal);
    let local = agent(AgentId::Local("qwen".into()), Vec::new());
    assert_eq!(alert(&snapshot(vec![local])), Alert::Normal);
}

#[test]
fn atencao_comeca_em_75_e_critico_em_90() {
    for (used, expected) in [
        (0, Alert::Normal),
        (74, Alert::Normal),
        (75, Alert::Attention),
        (89, Alert::Attention),
        (90, Alert::Critical),
        (100, Alert::Critical),
    ] {
        let claude = agent(AgentId::Claude, vec![quota(Period::FiveHours, used)]);
        assert_eq!(alert(&snapshot(vec![claude])), expected, "{used}%");
    }
}

#[test]
fn vale_o_maior_uso_entre_periodos_e_agentes() {
    let claude = agent(
        AgentId::Claude,
        vec![quota(Period::FiveHours, 10), quota(Period::Weekly, 80)],
    );
    let codex = agent(AgentId::Codex, vec![quota(Period::FiveHours, 20)]);
    assert_eq!(alert(&snapshot(vec![claude, codex])), Alert::Attention);
    let claude = agent(AgentId::Claude, vec![quota(Period::Weekly, 30)]);
    let codex = agent(AgentId::Codex, vec![quota(Period::Weekly, 95)]);
    assert_eq!(alert(&snapshot(vec![claude, codex])), Alert::Critical);
}

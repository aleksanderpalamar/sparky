use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::engine::{CLAUDE, CODEX, latest};
use crate::domain::agent_engine::Engine;

fn pasta() -> tempfile::TempDir {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporária")
    };
    dir
}

fn gravar(path: &Path, texto: &str, idade: u64) {
    assert!(fs::write(path, texto).is_ok());
    let quando = SystemTime::now() - Duration::from_secs(idade);
    assert!(
        File::options()
            .append(true)
            .open(path)
            .and_then(|file| file.set_modified(quando))
            .is_ok()
    );
}

fn claude(model: &str, effort: &str, sidechain: bool) -> String {
    let value = serde_json::json!({"type":"assistant","isSidechain":sidechain,"effort":effort,"message":{"model":model}});
    format!("{value}\n")
}

fn codex(model: &str, effort: &str) -> String {
    let value =
        serde_json::json!({"type":"turn_context","payload":{"model":model,"effort":effort}});
    format!("{value}\n")
}

fn esperado(model: &str, effort: &str) -> Option<Engine> {
    Some(Engine {
        model: model.to_owned(),
        effort: Some(effort.to_owned()),
    })
}

#[test]
fn vale_a_ultima_resposta_da_conversa_mais_recente() {
    let dir = pasta();
    let antiga = claude("claude-sonnet-5-5", "high", false);
    let nova =
        claude("claude-opus-5-5", "xhigh", false) + &claude("claude-opus-5-5", "medium", false);
    gravar(&dir.path().join("antiga.jsonl"), &antiga, 90);
    gravar(&dir.path().join("nova.jsonl"), &nova, 5);
    assert_eq!(
        latest(dir.path(), CLAUDE),
        esperado("claude-opus-5-5", "medium")
    );
}

#[test]
fn subagente_resposta_sintetica_e_linha_cortada_sao_ignorados() {
    let dir = pasta();
    let texto = claude("claude-opus-5-5", "high", false)
        + &claude("claude-haiku-5-5", "low", true)
        + &claude("<synthetic>", "low", false)
        + "{\"type\":\"assistant\",\"message\":{\"mod";
    gravar(&dir.path().join("a.jsonl"), &texto, 0);
    assert_eq!(
        latest(dir.path(), CLAUDE),
        esperado("claude-opus-5-5", "high")
    );
}

#[test]
fn conversa_do_codex_sem_modelo_passa_para_a_anterior() {
    let dir = pasta();
    gravar(
        &dir.path().join("a.jsonl"),
        &codex("gpt-6.3-astra", "medium"),
        60,
    );
    gravar(
        &dir.path().join("b.jsonl"),
        "{\"type\":\"session_meta\"}\n",
        0,
    );
    assert_eq!(
        latest(dir.path(), CODEX),
        esperado("gpt-6.3-astra", "medium")
    );
}

#[test]
fn acha_o_modelo_antes_de_muito_texto_e_aceita_linha_gigante() {
    let dir = pasta();
    let enchimento = format!("{{\"type\":\"x\",\"t\":\"{}\"}}\n", "a".repeat(700_000));
    let texto = enchimento.clone() + &codex("gpt-6.3-astra", "high") + &enchimento;
    gravar(&dir.path().join("a.jsonl"), &texto, 0);
    assert_eq!(latest(dir.path(), CODEX), esperado("gpt-6.3-astra", "high"));
}

#[test]
fn sem_conversas_nao_ha_modelo() {
    assert_eq!(latest(pasta().path(), CLAUDE), None);
    assert_eq!(latest(Path::new("/nao/existe"), CODEX), None);
}

use std::sync::Arc;

use iced::{Point, Size, mouse};
use iced_layershell::reexport::{
    KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};
use sparky_theme::Skin;

use super::message::Message;
use super::outside::{self, NAMESPACE};
use super::tray_test_support::{bar, messages, removes};
use super::update::update;
use super::view;
use crate::domain::monitor::{Monitor, Strip};
use crate::domain::panel::PanelKind;
use crate::ports::fake::FakeOutputs;
use crate::ui::center_test_support::exercise;

const PAINEIS: [PanelKind; 6] = [
    PanelKind::Clock,
    PanelKind::Audio,
    PanelKind::Network,
    PanelKind::Bluetooth,
    PanelKind::Agents,
    PanelKind::Pomodoro,
];

fn superficies(output: &[Message]) -> Vec<(iced::window::Id, NewLayerShellSettings)> {
    output
        .iter()
        .filter_map(|message| match message {
            Message::NewLayerShell { settings, id } => Some((*id, settings.clone())),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn todo_painel_abre_a_seis_pixels_da_barra() {
    for kind in PAINEIS {
        let mut bar = bar();
        let output = messages(update(&mut bar, Message::Panel(kind)));
        let criadas = superficies(&output);
        let nomes: Vec<_> = criadas
            .iter()
            .filter_map(|(_, s)| s.namespace.as_deref())
            .collect();
        assert_eq!(nomes, [NAMESPACE, "sparky-quick-panel"], "{kind:?}");
        let margem = criadas.last().and_then(|(_, s)| s.margin);
        assert_eq!(margem, Some((6, 10, 0, 0)), "{kind:?}");
    }
}

#[tokio::test]
async fn trocar_de_area_pela_barra_fecha_o_painel() {
    let mut bar = bar();
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Audio)));
    let painel = bar.panels.open.map(|open| open.window);
    let output = messages(update(&mut bar, Message::FocusWorkspace(1)));
    assert!(bar.panels.open.is_none());
    assert!(painel.is_some_and(|painel| removes(&output, painel)));
}

#[tokio::test]
async fn cada_monitor_recebe_uma_area_que_fecha_o_painel() {
    let mut bar = bar();
    bar.attach_outputs(Arc::new(FakeOutputs(vec![
        monitor("DP-1", Strip::Shown),
        monitor("HDMI-A-1", Strip::Hidden),
    ])));
    let output = messages(update(&mut bar, Message::Panel(PanelKind::Audio)));
    let areas = superficies(&output)
        .into_iter()
        .filter(|(_, settings)| settings.namespace.as_deref() == Some(NAMESPACE))
        .collect::<Vec<_>>();
    let saidas: Vec<_> = areas
        .iter()
        .filter_map(|(_, settings)| match &settings.output_option {
            OutputOption::OutputName(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(saidas, ["DP-1", "HDMI-A-1"]);
    let topos: Vec<_> = areas
        .iter()
        .filter_map(|(_, settings)| settings.margin.map(|margin| margin.0))
        .collect();
    assert_eq!(topos, [26, 0]);
    let janelas: Vec<_> = areas.iter().map(|(id, _)| *id).collect();
    assert_eq!(bar.panels.outside, janelas);
    let output = messages(update(&mut bar, Message::ClosePanel));
    assert!(janelas.iter().all(|janela| removes(&output, *janela)));
    assert!(bar.panels.outside.is_empty());
}

#[tokio::test]
async fn a_area_de_fora_cobre_a_tela_cheia_e_nao_pega_o_teclado() {
    let mut bar = bar();
    let output = messages(update(&mut bar, Message::Panel(PanelKind::Agents)));
    let area = superficies(&output)
        .into_iter()
        .find(|(_, settings)| settings.namespace.as_deref() == Some(NAMESPACE))
        .map(|(_, settings)| settings);
    let Some(area) = area else {
        panic!("deveria criar a área de fora")
    };
    assert!(matches!(area.layer, Layer::Overlay));
    assert_eq!(area.keyboard_interactivity, KeyboardInteractivity::None);
    assert_eq!(area.margin, Some((26, 0, 0, 0)));
}

#[tokio::test]
async fn clicar_fora_ou_numa_parte_vazia_da_barra_pede_para_fechar() {
    for botao in [mouse::Button::Left, mouse::Button::Right] {
        assert!(clique(outside::view(), Size::new(300.0, 200.0), botao));
    }
    let mut bar = bar();
    let barra = iced::window::Id::unique();
    let tamanho = Size::new(1200.0, 26.0);
    assert!(!clique(
        view::view(&bar, barra),
        tamanho,
        mouse::Button::Left
    ));
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Audio)));
    assert!(clique(
        view::view(&bar, barra),
        tamanho,
        mouse::Button::Left
    ));
}

#[tokio::test]
async fn trocar_de_painel_deixa_uma_area_so() {
    let mut bar = bar();
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Audio)));
    let antigas = bar.panels.outside.clone();
    let output = messages(update(&mut bar, Message::Panel(PanelKind::Network)));
    assert!(antigas.iter().all(|janela| removes(&output, *janela)));
    assert_eq!(bar.panels.outside.len(), 1);
    assert_ne!(bar.panels.outside, antigas);
}

fn monitor(name: &str, strip: Strip) -> Monitor {
    Monitor {
        name: name.to_owned(),
        strip,
    }
}

fn clique(tela: iced::Element<'_, Message>, tamanho: Size, botao: mouse::Button) -> bool {
    let (_, mensagens) = exercise(
        tela,
        Skin::default(),
        tamanho,
        Point::new(250.0, 13.0),
        botao,
    );
    mensagens
        .iter()
        .any(|mensagem| matches!(mensagem, Message::ClosePanel))
}

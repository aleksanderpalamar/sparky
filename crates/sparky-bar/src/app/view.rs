use iced::widget::{container, mouse_area, row};
use iced::{Alignment, Element, Length};

use crate::app::message::Message;
use crate::app::state::Bar;
use crate::domain::panel::PanelKind;
use crate::ui::bell::bell;
use crate::ui::clock::clock;
use crate::ui::menu::menu;
use crate::ui::tray::tray;
use crate::ui::underline::underlined;
use crate::ui::workspaces::workspaces;

pub fn view(bar: &Bar, window: iced::window::Id) -> Element<'_, Message> {
    if let Some(open) = bar.panels.open.filter(|open| open.window == window) {
        return crate::ui::panels::view(
            bar.skin(),
            &bar.panels,
            &bar.center,
            &bar.pomodoro,
            open.kind,
        );
    }
    if bar.panels.outside.contains(&window) {
        return super::outside::view();
    }
    let open = bar.tray().menu().filter(|menu| menu.window == window);
    match open.and_then(|menu| bar.tray().tray().item(&menu.address)) {
        Some(item) => menu(bar.skin(), &item.menu),
        None => strip(bar, window),
    }
}

fn strip(bar: &Bar, window: iced::window::Id) -> Element<'_, Message> {
    let skin = bar.skin();
    let panel = bar.panels.open.map(|open| open.kind);
    let left = container(workspaces(skin, bar.slots(), Message::FocusWorkspace))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Start);
    let center = row![
        clock(
            skin,
            bar.clock(),
            Message::ToggleClock,
            Message::Panel(PanelKind::Clock),
        ),
        underlined(
            bell(skin, bar.center.bell(), Message::Panel(PanelKind::Clock)),
            (panel == Some(PanelKind::Clock)).then_some(skin.accent),
        ),
        pomodoro_applet(bar),
    ]
    .height(Length::Fill);
    let right = container(tray(
        skin,
        bar.tray().tray().items(),
        window,
        bar.tray().drawers.progress(window),
        crate::domain::quota_alert::alert(&bar.panels.agents),
        panel,
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::End);

    let strip = mouse_area(
        container(row![left, center, right].height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(background(*skin)),
    );
    match panel {
        Some(_) => strip.on_press(Message::ClosePanel).into(),
        None => strip.into(),
    }
}

fn pomodoro_applet(bar: &Bar) -> Element<'_, Message> {
    let state = &bar.pomodoro;
    let face = crate::ui::pomodoro::face(
        state.timer.activity(),
        state.timer.cycle().phase,
        state.timer.remaining(state.moment),
    );
    let open = bar
        .panels
        .open
        .is_some_and(|open| open.kind == PanelKind::Pomodoro);
    let face = match open {
        true => face.opened(),
        false => face,
    };
    crate::ui::pomodoro::applet(bar.skin(), face, Message::Panel(PanelKind::Pomodoro))
}

fn background(skin: sparky_theme::Skin) -> impl Fn(&iced::Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(skin.background.into()),
        text_color: Some(skin.foreground),
        ..container::Style::default()
    }
}

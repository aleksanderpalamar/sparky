use iced::Task;

use crate::app::message::Message;
use crate::app::state::Bar;
use crate::app::tray_actions;

pub fn update(bar: &mut Bar, message: Message) -> Task<Message> {
    match message {
        Message::Palette(palette) => {
            bar.apply_palette(palette);
            let icons = crate::adapters::icons::Icons::shared();
            bar.tray_mut()
                .follow_icon_theme(&icons.theme_name(), |icon| icons.refreshed(icon));
        }
        Message::WorkspacesChanged => bar.refresh_workspaces(),
        Message::Tick => {
            bar.tick(chrono::Local::now().naive_local());
            bar.pomodoro.tick(std::time::Instant::now());
            let agents = super::panel_agents::refresh_if_due(bar);
            return match bar.panels.open.map(|open| open.kind) {
                Some(crate::domain::panel::PanelKind::Agents) => agents,
                _ => pending([agents, super::panel_network::sample(bar)]),
            };
        }
        Message::AgentsReady(client) => {
            bar.panels.agent_client = Some(client);
            return super::panel_agents::refresh_if_due(bar);
        }
        Message::AgentsSnapshot(id, result) => super::panel_agents::received(bar, id, result),
        Message::AgentsRefresh => return super::panel_agents::refresh(bar),
        Message::AgentsSelector => bar.panels.agent_selector = !bar.panels.agent_selector,
        Message::AgentsLaunch(agent) => return super::panel_agents::launch(bar, agent),
        Message::AgentsLaunched(result) => return super::panel_agents::launched(bar, result),
        Message::AgentsStop(model) => return super::panel_agents::stop(bar, model),
        Message::AgentsStopped(result) => return super::panel_agents::stopped(bar, result),
        Message::FocusWorkspace(id) => {
            report(bar.focus(id));
            return super::panel_actions::close(bar);
        }
        Message::ToggleClock => bar.toggle_clock(),
        Message::Power(action) => return super::power::choose(bar, action),
        Message::Pomodoro(action) => bar.pomodoro.apply(action, std::time::Instant::now()),
        Message::Notifications(event) => return super::notifications::event(bar, event),
        Message::NotificationCommand(command) => {
            return super::notifications::request(bar, command);
        }
        Message::NotificationFinished(id, result) => {
            bar.panels
                .finish(id, crate::domain::panel::PanelKind::Clock, result)
        }
        Message::Calendar(action) => bar.center.calendar.apply(action),
        Message::CenterGeometry(id, size) => return super::center_geometry::apply(bar, id, size),
        Message::Tray(change) => return tray_actions::apply(bar, change),
        Message::Bluetooth(item, state) => {
            bar.panels.bluetooth = state;
            return super::bluetooth::apply(bar, item);
        }
        Message::TrayHover(window, expansion) => {
            let open = bar.tray().menu().is_some();
            bar.tray_mut()
                .drawers
                .hover(window, expansion, open, std::time::Instant::now());
        }
        Message::TrayFrame(now) => bar.tray_mut().drawers.advance(now),
        Message::TrayReady(client) => bar.tray_mut().connect(client),
        Message::TrayActivate(address) => return tray_actions::activate(bar, address),
        Message::TrayMenu(address) => return tray_actions::open_menu(bar, address),
        Message::TrayChoose(entry) => return tray_actions::choose(bar, entry),
        Message::CloseMenu => {
            return Task::batch([
                super::panel_actions::close(bar),
                tray_actions::close_menu(bar),
            ]);
        }
        other => return super::panel_update::update(bar, other),
    }
    Task::none()
}

fn report(result: Result<(), sparky_ipc::IpcError>) {
    if let Err(error) = result {
        eprintln!("sparky-bar: o sparky recusou trocar de área: {error}");
    }
}

fn pending(tasks: [Task<Message>; 2]) -> Task<Message> {
    let busy: Vec<_> = tasks.into_iter().filter(|task| task.units() > 0).collect();
    match busy.is_empty() {
        true => Task::none(),
        false => Task::batch(busy),
    }
}

use iced::alignment::Vertical;
use iced::widget::{
    Column, Space, button, column, container, mouse_area, row, scrollable, stack, text,
};
use iced::{Background, Border, Element, Length};
use sparky_theme::Skin;

use crate::app::job_list::Finished;
use crate::app::jobs::{Job, Work};
use crate::app::message::{Message, OperationsEvent};
use crate::app::state::Files;
use crate::domain::transfer::{Action, Ending};
use crate::i18n;
use crate::view::status::progress;
use fluent_bundle::FluentArgs;

pub fn layer<'a>(files: &'a Files, base: Element<'a, Message>) -> Element<'a, Message> {
    let backdrop = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::Operations(OperationsEvent::Close));
    let centered = container(pane(files))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);
    stack![base, backdrop, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn pane(files: &Files) -> Element<'static, Message> {
    let skin = files.skin;
    let mut heading = row![
        text(i18n::text("menu-operations"))
            .size(16)
            .width(Length::Fill)
    ]
    .spacing(8)
    .align_y(Vertical::Center);
    if !files.finished.is_empty() {
        heading = heading.push(
            button(text(i18n::text("jobs-clear")).size(12))
                .on_press(Message::Operations(OperationsEvent::ClearHistory)),
        );
    }
    let heading = heading.push(button("×").on_press(Message::Operations(OperationsEvent::Close)));
    let running: Vec<Element<'static, Message>> = match files.jobs.is_empty() {
        true => vec![quiet(skin, i18n::text("jobs-none"))],
        false => files
            .jobs
            .iter()
            .map(|job| running_row(skin, job))
            .collect(),
    };
    let mut body = column![Column::with_children(running).spacing(6)].spacing(12);
    if !files.finished.is_empty() {
        let past = files
            .finished
            .iter()
            .rev()
            .map(|done| quiet(skin, describe(done)));
        body = body.push(Column::with_children(past).spacing(4));
    }
    let content = column![heading, scrollable(body)].spacing(12);
    container(content)
        .width(480)
        .max_height(limit(files.size.height))
        .padding(16)
        .style(move |_| container::Style {
            background: Some(Background::Color(skin.raised)),
            text_color: Some(skin.foreground),
            border: Border {
                color: skin.accent,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

const MARGIN: f32 = 48.0;
const SMALLEST: f32 = 160.0;

fn limit(height: f32) -> f32 {
    (height - MARGIN).max(SMALLEST)
}

fn running_row(skin: Skin, job: &Job) -> Element<'static, Message> {
    let paused = job.control.is_paused();
    let (label, toggle, event) = match paused {
        true => (
            i18n::with("job-paused", "progress", progress(job)),
            "jobs-resume",
            OperationsEvent::Resume(job.id),
        ),
        false => (progress(job), "jobs-pause", OperationsEvent::Pause(job.id)),
    };
    row![
        text(label).size(13).color(skin.accent).width(Length::Fill),
        button(text(i18n::text(toggle)).size(12)).on_press(Message::Operations(event)),
        button(text(i18n::text("jobs-cancel")).size(12))
            .on_press(Message::Operations(OperationsEvent::Cancel(job.id))),
    ]
    .spacing(8)
    .align_y(Vertical::Center)
    .into()
}

fn quiet(skin: Skin, label: String) -> Element<'static, Message> {
    text(label).size(12).color(skin.dark_foreground).into()
}

pub fn describe(done: &Finished) -> String {
    let kind = match done.work {
        Work::Transfer(Action::Copy) => "job-kind-copy",
        Work::Transfer(Action::Move) => "job-kind-move",
        Work::Extract => "job-kind-extract",
    };
    let mut args = FluentArgs::new();
    args.set("kind", i18n::text(kind));
    args.set("count", done.items);
    let key = match &done.ending {
        Ending::Finished => "history-finished",
        Ending::Cancelled => "history-cancelled",
        Ending::Failed { name, error } => {
            args.set("name", name.clone());
            args.set("error", error.clone());
            "history-failed"
        }
    };
    i18n::message(key, Some(&args))
}

#[cfg(test)]
mod tests {
    use super::limit;

    #[test]
    fn painel_cabe_na_janela_e_nunca_some() {
        assert_eq!(limit(360.0), 312.0);
        assert_eq!(limit(100.0), 160.0);
    }
}

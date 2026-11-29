use iced::alignment::Vertical;
use iced::widget::{button, container, row, text, text_input};
use iced::{Element, Length};
use sparky_theme::Skin;

use crate::app::jobs::{Job, Pending, Work};
use crate::app::message::{Message, OperationsEvent};
use crate::app::state::{Files, Mode};
use crate::domain::clip::Clip;
use crate::domain::entry::Kind;
use crate::domain::transfer::Action;
use crate::domain::wording::summary;
use crate::i18n;
use crate::view::batch_preview::preview;
use crate::view::search_status;
use fluent_bundle::FluentArgs;
use sparky_ui::notice::Notice;
use sparky_ui::prompt::PROMPT;
use sparky_ui::style::{self, Highlight, PADDING, SMALL_TEXT, SPACING, STATUS_HEIGHT, TEXT_SIZE};

const PROMPT_WIDTH: f32 = 420.0;

pub fn status(files: &Files) -> Element<'_, Message> {
    let skin = files.skin;
    let content = match &files.mode {
        Mode::Browse => browsing(files),
        Mode::Filter => prompt(files, i18n::text("filter"), i18n::text("filter-hint")),
        Mode::Search => prompt(files, i18n::text("search"), i18n::text("search-keys")),
        Mode::Rename(_) => prompt(files, i18n::text("rename"), i18n::text("confirm-hint")),
        Mode::BatchRename(names) => prompt(
            files,
            i18n::with("batch-rename", "count", names.len().to_string()),
            preview(files, names),
        ),
        Mode::Create => prompt(files, i18n::text("create-hint"), i18n::text("create-keys")),
        Mode::New(Kind::Directory) => {
            prompt(files, i18n::text("new-folder"), i18n::text("create-keys"))
        }
        Mode::New(Kind::File) => prompt(files, i18n::text("new-file"), i18n::text("create-keys")),
        Mode::Destination(clip) => prompt(files, destination(clip), i18n::text("destination-hint")),
        Mode::Compress(_) => prompt(files, i18n::text("compress"), i18n::text("compress-keys")),
        Mode::Location(_) => prompt(files, i18n::text("location"), i18n::text("location-keys")),
        Mode::ConfirmDelete(_) => browsing(files),
        Mode::Conflict(pending) => text(conflict(pending))
            .size(TEXT_SIZE)
            .color(skin.urgent)
            .into(),
        Mode::ConfirmEmptyTrash(count) => text(i18n::with(
            "confirm-empty-trash",
            "count",
            count.to_string(),
        ))
        .size(TEXT_SIZE)
        .color(skin.urgent)
        .into(),
    };
    container(content)
        .height(STATUS_HEIGHT)
        .width(Length::Fill)
        .padding([0.0, PADDING])
        .align_y(Vertical::Center)
        .style(move |_| style::panel(skin))
        .into()
}

fn destination(clip: &Clip) -> String {
    match clip {
        Clip::Cut(_) => i18n::text("move-to"),
        Clip::Copy(_) => i18n::text("copy-to"),
    }
}

pub fn conflict(pending: &Pending) -> String {
    let mut args = FluentArgs::new();
    let index = pending.decided.len();
    args.set("count", pending.sources.len());
    args.set("index", index + 1);
    let name = pending
        .sources
        .get(index)
        .and_then(|source| source.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    args.set("name", name);
    let key = match pending.sources.len() {
        1 => "conflict-question",
        _ => "conflict-item",
    };
    i18n::message(key, Some(&args))
}

pub fn progress(job: &Job) -> String {
    let key = match job.work {
        Work::Transfer(Action::Copy) => "job-copying",
        Work::Transfer(Action::Move) => "job-moving",
        Work::Extract => "job-extracting",
    };
    let mut args = FluentArgs::new();
    args.set("done", job.progress.items_done);
    args.set("total", job.progress.items_total);
    args.set("percent", job.progress.percent());
    i18n::message(key, Some(&args))
}

fn browsing(files: &Files) -> Element<'_, Message> {
    let skin = files.skin;
    let left: Element<'_, Message> = match (files.drag_status(), files.jobs.as_slice()) {
        (Some(hint), _) => text(hint)
            .color(skin.accent)
            .size(TEXT_SIZE)
            .width(Length::Fill)
            .into(),
        (None, [only]) => jobs_button(skin, progress(only)),
        (None, [_, _, ..]) => jobs_button(skin, running(&files.jobs)),
        (None, []) => browsing_text(files, files.notice.as_ref())
            .size(TEXT_SIZE)
            .width(Length::Fill)
            .into(),
    };
    let hints = match files.size.width < 720.0 {
        true => "short-hints",
        false => "browse-hints",
    };
    row![left, hint(skin, i18n::text(hints))]
        .spacing(SPACING)
        .align_y(Vertical::Center)
        .into()
}

pub fn running(jobs: &[Job]) -> String {
    let done: u64 = jobs.iter().map(|job| job.progress.bytes_done).sum();
    let total: u64 = jobs.iter().map(|job| job.progress.bytes_total).sum();
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    let mut args = FluentArgs::new();
    args.set("count", jobs.len());
    args.set("percent", percent);
    i18n::message("jobs-running", Some(&args))
}

fn jobs_button(skin: Skin, label: String) -> Element<'static, Message> {
    button(text(label).size(TEXT_SIZE).color(skin.accent))
        .padding(0)
        .width(Length::Fill)
        .on_press(Message::Operations(OperationsEvent::Open))
        .style(move |_, status| style::entry(skin, Highlight::Plain, status))
        .into()
}

fn browsing_text<'a>(files: &Files, notice: Option<&Notice>) -> iced::widget::Text<'a> {
    let skin = files.skin;
    match (notice, &files.search) {
        (Some(notice), _) => text(notice.text().to_owned()).color(notice.color(skin)),
        (None, Some(search)) => text(search_status::summary(files, search)).color(skin.foreground),
        (None, None) => text(summary(
            files.listing.len(),
            files.listing.marked_count(),
            files.clip.as_ref(),
        ))
        .color(skin.foreground),
    }
}

fn prompt<'a>(files: &'a Files, label: String, keys: String) -> Element<'a, Message> {
    let skin = files.skin;
    let input = text_input("", &files.input)
        .id(PROMPT)
        .on_input(Message::Typed)
        .on_submit(Message::Submit)
        .size(TEXT_SIZE)
        .width(PROMPT_WIDTH)
        .style(style::input);
    row![
        text(label).size(TEXT_SIZE).color(skin.accent),
        input,
        hint(skin, keys)
    ]
    .spacing(SPACING)
    .align_y(Vertical::Center)
    .into()
}

fn hint(skin: Skin, keys: String) -> Element<'static, Message> {
    text(keys)
        .size(SMALL_TEXT)
        .color(skin.dark_foreground)
        .into()
}

use crate::domain::context::{Action, Offer, Row, item};
use crate::domain::context_label::label;
use crate::domain::preferences::Preference;
use crate::domain::typing::Typing;
use crate::domain::zoom::ZoomStep;

pub(super) fn travel(offer: Offer) -> Vec<Row> {
    vec![
        item(Action::Back, offer.back),
        item(Action::Forward, offer.forward),
        item(Action::EditLocation, true),
        Row::Separator,
    ]
}

pub(super) fn background(offer: Offer) -> Vec<Row> {
    vec![
        item(Action::NewFolder, true),
        item(Action::NewFile, true),
        item(Action::OpenWith, true),
        item(Action::OpenTerminal, true),
        Row::Separator,
        item(Action::Paste, offer.clip),
        item(Action::SelectAll, offer.entries),
        item(Action::CopyPath, true),
        Row::Separator,
        item(Action::Operations, offer.operations),
        Row::Separator,
        item(Action::Zoom(ZoomStep::In), true),
        item(Action::Zoom(ZoomStep::Reset), true),
        item(Action::Zoom(ZoomStep::Out), true),
        Row::Separator,
        check(Preference::FoldersFirst, offer.folders_first),
        check(Preference::SingleClick, offer.single_click),
        check(Preference::ShowRecents, offer.show_recents),
        Row::Separator,
        typing(Typing::Shortcuts, offer.typing),
        typing(Typing::Search, offer.typing),
        typing(Typing::Path, offer.typing),
        typing(Typing::Prefix, offer.typing),
        Row::Separator,
        item(Action::Properties, true),
    ]
}

fn check(preference: Preference, checked: bool) -> Row {
    let action = Action::Toggle(preference);
    Row::Check {
        action,
        label: label(action).0,
        checked,
    }
}

fn typing(mode: Typing, current: Typing) -> Row {
    let action = Action::Typing(mode);
    Row::Check {
        action,
        label: label(action).0,
        checked: mode == current,
    }
}

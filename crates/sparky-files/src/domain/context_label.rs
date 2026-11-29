use crate::domain::context::Action;
use crate::domain::preferences::Preference;
use crate::domain::typing::Typing;
use crate::domain::zoom::ZoomStep;

pub fn label(action: Action) -> (&'static str, &'static str) {
    match action {
        Action::Open => ("menu-open", "Enter"),
        Action::OpenWith => ("menu-open-with", ""),
        Action::Cut => ("menu-cut", "Ctrl+X"),
        Action::Copy => ("menu-copy", "Ctrl+C"),
        Action::MoveTo => ("menu-move-to", ""),
        Action::CopyTo => ("menu-copy-to", ""),
        Action::Rename => ("menu-rename", "F2"),
        Action::Compress => ("menu-compress", ""),
        Action::Extract => ("menu-extract", "e"),
        Action::Email => ("menu-email", ""),
        Action::Trash => ("menu-trash", "Delete"),
        Action::Delete => ("menu-delete", "Shift+Delete"),
        Action::Properties => ("menu-properties", "Alt+Enter"),
        Action::NewFolder => ("menu-new-folder", "Ctrl+Shift+N"),
        Action::NewFile => ("menu-new-file", ""),
        Action::Paste => ("menu-paste", "Ctrl+V"),
        Action::SelectAll => ("menu-select-all", "Ctrl+A"),
        Action::Restore => ("menu-restore", ""),
        Action::RestoreAll => ("menu-restore-all", ""),
        Action::Tag(Some(color)) => (color.label(), ""),
        Action::Tag(None) => ("menu-no-color", ""),
        Action::RemoveBookmark => ("menu-remove-bookmark", ""),
        Action::Back => ("menu-back", "Alt+←"),
        Action::Forward => ("menu-forward", "Alt+→"),
        Action::EditLocation => ("menu-edit-location", "Ctrl+L"),
        Action::OpenInNewTab => ("menu-open-in-new-tab", "Ctrl+Enter"),
        Action::OpenInNewWindow => ("menu-open-in-new-window", "Shift+Enter"),
        Action::Zoom(ZoomStep::In) => ("menu-zoom-in", "Ctrl+="),
        Action::Zoom(ZoomStep::Reset) => ("menu-zoom-reset", "Ctrl+0"),
        Action::Zoom(ZoomStep::Out) => ("menu-zoom-out", "Ctrl+-"),
        Action::Toggle(Preference::FoldersFirst) => ("menu-folders-first", ""),
        Action::Toggle(Preference::SingleClick) => ("menu-single-click", ""),
        Action::OpenItemLocation => ("open-item-location", ""),
        Action::Gallery => ("menu-gallery", ""),
        Action::Operations => ("menu-operations", ""),
        Action::ExtractTo => ("menu-extract-to", ""),
        Action::Typing(Typing::Shortcuts) => ("menu-typing-shortcuts", ""),
        Action::Typing(Typing::Search) => ("menu-typing-search", ""),
        Action::Typing(Typing::Path) => ("menu-typing-path", ""),
        Action::Typing(Typing::Prefix) => ("menu-typing-prefix", ""),
    }
}

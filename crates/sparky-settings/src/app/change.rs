use sparky_config::{Config, Editor, parse};

use crate::app::state::{Settings, Source, Target};
use crate::domain::field::Field;
use crate::domain::value::{Value, shown, store};
use crate::ports::CompositorError;

pub(crate) struct Draft {
    editor: Editor,
    contents: String,
    config: Config,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Saved {
    Yes,
    No,
}

impl Settings {
    pub fn set(&mut self, field: Field, value: Value) {
        let label = format!("{}: {}", field.label(), shown(&value));
        match (field, &value) {
            (Field::DockTintedIcons, Value::Flag(tinted)) => self.set_tint(&label, *tinted),
            _ => self.edit(&label, |editor| store(field, &value, editor)),
        }
    }

    pub fn release(&mut self) {
        let Some((target, value)) = self.sliding.take() else {
            return;
        };
        match target {
            Target::Field(field) => self.set(field, Value::Number(value)),
            Target::System(id) => self.choose(id, value.to_string()),
            Target::Autostart(_) => {}
        }
    }

    pub fn set_autostart(&mut self, entries: Vec<String>) {
        self.edit(&crate::i18n::text("section-autostart-label"), |editor| {
            editor.set_list("autostart", &entries)
        });
    }

    pub(crate) fn edit(&mut self, what: &str, change: impl FnOnce(&mut Editor)) {
        if let Some(draft) = self.draft(change) {
            self.commit(what, draft);
        }
    }

    pub(crate) fn draft(&mut self, change: impl FnOnce(&mut Editor)) -> Option<Draft> {
        let Source::Editable(editor) = &self.source else {
            self.fail(crate::i18n::text("config-broken"));
            return None;
        };
        let mut editor = editor.clone();
        change(&mut editor);
        let contents = editor.contents();
        match parse(&contents) {
            Ok(config) => Some(Draft {
                editor,
                contents,
                config,
            }),
            Err(error) => {
                self.fail(crate::i18n::with(
                    "config-would-be-invalid",
                    "reason",
                    &error.to_string(),
                ));
                None
            }
        }
    }

    pub(crate) fn commit(&mut self, what: &str, draft: Draft) -> Saved {
        if let Err(error) = self.services.store.save(&draft.contents) {
            self.fail(crate::i18n::with(
                "save-failed",
                "reason",
                &error.to_string(),
            ));
            return Saved::No;
        }
        self.source = Source::Editable(draft.editor);
        self.config = draft.config;
        self.announce(what);
        Saved::Yes
    }

    fn announce(&mut self, what: &str) {
        match self.services.compositor.reload() {
            Ok(()) => self.inform(crate::i18n::with("saved-applied", "value", what)),
            Err(CompositorError::Unreachable(_)) => {
                self.inform(crate::i18n::with("saved-next-start", "value", what))
            }
            Err(refused) => self.fail(refused),
        }
    }
}

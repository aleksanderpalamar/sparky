use sparky_icons::third_party_mode::ThirdParty;

use crate::app::change::Saved;
use crate::app::state::Settings;
use crate::domain::field::Field;
use crate::domain::value::{Value, store};

impl Settings {
    pub(crate) fn set_tint(&mut self, what: &str, tinted: bool) {
        let chosen = Value::Flag(tinted);
        let Some(draft) = self.draft(|editor| store(Field::DockTintedIcons, &chosen, editor))
        else {
            return;
        };
        let previous = ThirdParty::from_setting(self.config.dock.tinted_icons);
        if self.paint(ThirdParty::from_setting(tinted)) == Saved::No {
            return;
        }
        if self.commit(what, draft) == Saved::No {
            self.paint(previous);
        }
    }

    fn paint(&mut self, third_party: ThirdParty) -> Saved {
        match self.services.themes.repaint_icons(third_party) {
            Ok(()) => Saved::Yes,
            Err(error) => {
                self.fail(crate::i18n::with(
                    "save-failed",
                    "reason",
                    &error.to_string(),
                ));
                Saved::No
            }
        }
    }
}

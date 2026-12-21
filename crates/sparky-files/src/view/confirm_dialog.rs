use iced::alignment::Horizontal;
use iced::widget::{Space, button, column, container, mouse_area, row, stack, text};
use iced::{Element, Length};
use sparky_theme::Skin;
use sparky_ui::style;

use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::i18n;
use crate::view::style::{danger, dialog};

pub fn layer<'a>(files: &'a Files, base: Element<'a, Message>) -> Element<'a, Message> {
    let Some(prompt) = prompt(&files.mode) else {
        return base;
    };
    let backdrop = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::DialogCancel);
    let centered = container(pane(files.skin, prompt))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);
    stack![base, backdrop, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

struct Prompt {
    title: String,
    warning: String,
    action: String,
}

fn prompt(mode: &Mode) -> Option<Prompt> {
    match mode {
        Mode::ConfirmDelete(names) => Some(Prompt {
            title: question(names),
            warning: i18n::text("delete-warning"),
            action: i18n::text("delete"),
        }),
        Mode::ConfirmEmptyTrash(count) => Some(Prompt {
            title: i18n::text("empty-trash-question"),
            warning: i18n::counted("empty-trash-warning", *count),
            action: i18n::text("empty"),
        }),
        Mode::ConfirmRunAppImage(path) => Some(Prompt {
            title: i18n::with(
                "run-appimage-question",
                "name",
                shown(&path.to_string_lossy()),
            ),
            warning: i18n::text("run-appimage-warning"),
            action: i18n::text("run-appimage"),
        }),
        _ => None,
    }
}

pub fn question(names: &[String]) -> String {
    match names {
        [name] => i18n::with("delete-question-one", "name", shown(name)),
        names => i18n::with("delete-question-many", "count", names.len().to_string()),
    }
}

pub fn shown(name: &str) -> String {
    name.rsplit('/').next().unwrap_or(name).to_owned()
}

fn pane(skin: Skin, prompt: Prompt) -> Element<'static, Message> {
    let title = text(prompt.title)
        .size(15)
        .width(Length::Fill)
        .align_x(Horizontal::Center);
    let warning = text(prompt.warning)
        .size(13)
        .color(skin.dark_foreground)
        .width(Length::Fill)
        .align_x(Horizontal::Center);
    let cancel = choice(i18n::text("cancel"), Message::DialogCancel)
        .style(move |_, status| style::entry(skin, style::Highlight::Selected, status));
    let delete =
        choice(prompt.action, Message::DialogConfirm).style(move |_, status| danger(skin, status));
    let content = column![title, warning, row![cancel, delete].spacing(12)].spacing(16);
    container(content)
        .width(400)
        .padding(20)
        .style(move |_| dialog(skin, skin.lighter_background))
        .into()
}

fn choice(label: String, message: Message) -> button::Button<'static, Message> {
    button(
        text(label)
            .size(13)
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .width(Length::Fill)
    .padding([8, 12])
    .on_press(message)
}

#[cfg(test)]
mod tests {
    use super::{prompt, question};
    use crate::app::state::Mode;

    #[test]
    fn esvaziar_a_lixeira_pergunta_e_avisa_quantos_itens_serao_apagados() {
        let Some(um) = prompt(&Mode::ConfirmEmptyTrash(1)) else {
            panic!("sem diálogo para esvaziar a lixeira");
        };
        assert_eq!(um.title, "Esvaziar a lixeira?");
        assert_eq!(um.warning, "1 item será apagado permanentemente");
        assert_eq!(um.action, "Esvaziar");
        let varios = prompt(&Mode::ConfirmEmptyTrash(3)).map(|prompt| prompt.warning);
        assert_eq!(
            varios.as_deref(),
            Some("3 itens serão apagados permanentemente")
        );
        assert!(prompt(&Mode::Browse).is_none());
    }

    #[test]
    fn executar_appimage_pergunta_pelo_nome_e_avisa_do_risco() {
        let modo = Mode::ConfirmRunAppImage("/apps/Tool.AppImage".into());
        let Some(pergunta) = prompt(&modo) else {
            panic!("sem diálogo para executar o AppImage");
        };
        assert_eq!(pergunta.title, "Executar “Tool.AppImage”?");
        assert_eq!(pergunta.action, "Executar");
        assert!(pergunta.warning.contains("confia"));
    }

    #[test]
    fn a_pergunta_cita_o_nome_de_um_item_ou_a_contagem() {
        assert_eq!(
            question(&["Fotos/praia.jpg".to_owned()]),
            "Excluir permanentemente “praia.jpg”?"
        );
        assert_eq!(
            question(&["a".to_owned(), "b".to_owned()]),
            "Excluir permanentemente 2 itens selecionados?"
        );
    }
}

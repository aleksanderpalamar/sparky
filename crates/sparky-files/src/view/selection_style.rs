use iced::widget::container;
use iced::{Background, Border, Color};
use sparky_theme::Skin;
use sparky_ui::style::Highlight;

const ITEM_FILL: f32 = 0.16;
const BAND_FILL: f32 = 0.12;
const BAND_OUTLINE: f32 = 0.85;

pub fn item(skin: Skin, highlight: Highlight) -> container::Style {
    match highlight {
        Highlight::Plain => container::Style::default(),
        Highlight::Selected => container::Style {
            background: Some(Background::Color(tint(skin.foreground, ITEM_FILL))),
            ..container::Style::default()
        },
    }
}

pub fn band(skin: Skin) -> container::Style {
    container::Style {
        background: Some(Background::Color(tint(skin.foreground, BAND_FILL))),
        border: Border {
            color: tint(skin.foreground, BAND_OUTLINE),
            width: 1.0,
            ..Border::default()
        },
        ..container::Style::default()
    }
}

fn tint(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

#[cfg(test)]
mod tests {
    use super::{band, item};
    use iced::border::Radius;
    use iced::{Background, Color};
    use sparky_theme::{Palette, Skin};
    use sparky_ui::style::Highlight;

    fn fundo(style: &iced::widget::container::Style) -> Option<Color> {
        match style.background {
            Some(Background::Color(color)) => Some(color),
            _ => None,
        }
    }

    #[test]
    fn item_selecionado_tem_fundo_claro_cantos_retos_e_sem_borda() {
        let skin = Skin::new(Palette::default());
        let style = item(skin, Highlight::Selected);
        let Some(cor) = fundo(&style) else {
            panic!("item selecionado sem fundo");
        };
        assert_eq!(
            (cor.r, cor.g, cor.b),
            (skin.foreground.r, skin.foreground.g, skin.foreground.b)
        );
        assert!(cor.a > 0.0 && cor.a < 0.5);
        assert_eq!(style.border.width, 0.0);
        assert_eq!(style.border.radius, Radius::from(0.0));
        assert_eq!(fundo(&item(skin, Highlight::Plain)), None);
    }

    #[test]
    fn retangulo_tem_borda_clara_fundo_transparente_e_cantos_retos() {
        let skin = Skin::new(Palette::default());
        let style = band(skin);
        let Some(cor) = fundo(&style) else {
            panic!("retângulo sem fundo");
        };
        assert!(cor.a < 0.3);
        assert_eq!(style.border.width, 1.0);
        assert_eq!(style.border.color.r, skin.foreground.r);
        assert!(style.border.color.a > cor.a);
        assert_eq!(style.border.radius, Radius::from(0.0));
    }
}

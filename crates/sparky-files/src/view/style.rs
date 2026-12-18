use crate::domain::band::Cells;
use crate::domain::grid::{Layout, ViewMode};
use crate::domain::zoom::Zooms;
use iced::widget::{button, container};
use iced::{Background, Border, Color, Size};
use sparky_theme::Skin;
use sparky_ui::style::{HEADER_HEIGHT, PADDING, SIDEBAR_WIDTH, SPACING, STATUS_HEIGHT};

pub const APPLICATION_ID: &str = "sparky-files";
pub const WINDOW_WIDTH: f32 = 1000.0;
pub const WINDOW_HEIGHT: f32 = 640.0;
pub const MIN_SIZE: (u32, u32) = (480, 360);
pub const ROW_HEIGHT: f32 = 32.0;
pub const TILE_WIDTH: f32 = 112.0;
pub const TILE_HEIGHT: f32 = 124.0;
pub const SIZE_WIDTH: f32 = 90.0;
pub const DATE_WIDTH: f32 = 140.0;
pub const GRID_ICON: f32 = 56.0;
pub const LIST_ICON: f32 = 22.0;
pub const SCROLLBAR_WIDTH: f32 = 10.0;
const CHROME: f32 = HEADER_HEIGHT + ROW_HEIGHT + STATUS_HEIGHT;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub tile_width: f32,
    pub tile_height: f32,
    pub grid_icon: f32,
    pub row_height: f32,
    pub list_icon: f32,
}

pub fn metrics(zooms: Zooms) -> Metrics {
    let grid_icon = GRID_ICON * zooms.scale(ViewMode::Grid);
    let list_icon = LIST_ICON * zooms.scale(ViewMode::List);
    Metrics {
        tile_width: TILE_WIDTH + grid_icon - GRID_ICON,
        tile_height: TILE_HEIGHT + grid_icon - GRID_ICON,
        grid_icon,
        row_height: ROW_HEIGHT + list_icon - LIST_ICON,
        list_icon,
    }
}

pub fn rows_for(height: f32, row_height: f32) -> usize {
    ((height - CHROME) / row_height).floor().max(1.0) as usize
}

pub fn layout_for(mode: ViewMode, size: Size, metrics: Metrics) -> Layout {
    if mode == ViewMode::List {
        return Layout::new(1, rows_for(size.height, metrics.row_height));
    }
    let width = grid_width(size);
    let height = (size.height - HEADER_HEIGHT - STATUS_HEIGHT - PADDING * 2.0).max(1.0);
    Layout::new(
        ((width + SPACING) / (metrics.tile_width + SPACING)).floor() as usize,
        ((height + SPACING) / (metrics.tile_height + SPACING)).floor() as usize,
    )
}

pub fn cells_for(
    mode: ViewMode,
    size: Size,
    metrics: Metrics,
    layout: Layout,
    top: usize,
) -> (Cells, f32) {
    match mode {
        ViewMode::List => (
            Cells {
                columns: 1,
                width: f32::MAX / 4.0,
                height: metrics.row_height,
                gap: 0.0,
                top,
            },
            0.0,
        ),
        ViewMode::Grid => {
            let width = grid_width(size);
            let gaps = SPACING * layout.columns.saturating_sub(1) as f32;
            let cells = Cells {
                columns: layout.columns,
                width: ((width - gaps) / layout.columns as f32).max(1.0),
                height: metrics.tile_height,
                gap: SPACING,
                top,
            };
            (cells, PADDING)
        }
    }
}

fn grid_width(size: Size) -> f32 {
    (size.width - SIDEBAR_WIDTH - SCROLLBAR_WIDTH - PADDING * 2.0).max(1.0)
}

pub fn dialog(skin: Skin, fill: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color { a: 1.0, ..fill })),
        text_color: Some(skin.foreground),
        border: Border {
            color: skin.accent,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn danger(skin: Skin, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => skin.background,
        _ => Color::TRANSPARENT,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: skin.urgent,
        border: Border {
            color: skin.urgent,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::{CHROME, ROW_HEIGHT, layout_for, metrics, rows_for};
    use crate::domain::grid::ViewMode;
    use crate::domain::zoom::Zooms;
    use iced::Size;

    #[test]
    fn as_linhas_cabem_no_que_sobra_da_janela() {
        assert_eq!(rows_for(CHROME + ROW_HEIGHT * 10.0 + 5.0, ROW_HEIGHT), 10);
    }

    #[test]
    fn zoom_da_grade_muda_so_a_grade_e_o_da_lista_so_a_lista() {
        let size = Size::new(1000.0, 640.0);
        let padrao = metrics(Zooms::default());
        let grade = metrics(Zooms {
            grid: 200,
            list: 100,
        });
        assert!(grade.grid_icon > padrao.grid_icon);
        assert_eq!(grade.row_height, padrao.row_height);
        let antes = layout_for(ViewMode::Grid, size, padrao);
        let depois = layout_for(ViewMode::Grid, size, grade);
        assert!(depois.columns < antes.columns);
        let lista = metrics(Zooms {
            grid: 100,
            list: 50,
        });
        assert!(
            layout_for(ViewMode::List, size, lista).rows
                > layout_for(ViewMode::List, size, padrao).rows
        );
        assert_eq!(lista.tile_width, padrao.tile_width);
    }

    #[test]
    fn janela_minuscula_ainda_mostra_uma_linha() {
        assert_eq!(rows_for(10.0, ROW_HEIGHT), 1);
    }

    #[test]
    fn dialogos_flutuantes_ficam_opacos_mesmo_com_o_vidro() {
        let skin = sparky_theme::Skin::new(sparky_theme::Palette {
            glass: true,
            ..sparky_theme::Palette::SPARKY
        });
        let style = super::dialog(skin, skin.background);
        let Some(iced::Background::Color(fill)) = style.background else {
            panic!("o diálogo precisa de fundo de cor");
        };
        assert_eq!(fill.a, 1.0);
        assert_eq!(fill.r, skin.background.r);
    }
}

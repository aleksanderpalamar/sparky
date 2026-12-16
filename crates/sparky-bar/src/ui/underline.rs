use iced::widget::{Space, container, stack};
use iced::{Alignment, Color, Element, Length};

const THICKNESS: f32 = 2.0;

pub fn underlined<'a, M: 'a>(
    body: impl Into<Element<'a, M>>,
    color: Option<Color>,
) -> Element<'a, M> {
    let mark = container(Space::new().width(Length::Fill).height(THICKNESS)).style(move |_| {
        container::Style {
            background: color.map(Into::into),
            ..container::Style::default()
        }
    });
    let edge = container(mark)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::End);
    stack![body.into(), edge].into()
}

use super::open_habit::{Habit, Habits};

#[test]
fn cada_tipo_guarda_a_sua_escolha_e_a_ultima_vale() {
    let mut habits = Habits::default();
    assert_eq!(habits.recall("model/stl"), None);
    habits.remember("model/stl", Habit::Open);
    habits.remember("text/plain", Habit::Save);
    habits.remember("model/stl", Habit::Save);
    assert_eq!(habits.recall("model/stl"), Some(Habit::Save));
    assert_eq!(habits.recall("text/plain"), Some(Habit::Save));
    assert_eq!(habits.recall("image/png"), None);
}

#[test]
fn o_texto_salvo_volta_igual_e_linhas_estranhas_sao_ignoradas() {
    let mut habits = Habits::default();
    habits.remember("model/stl", Habit::Open);
    habits.remember("text/plain", Habit::Save);
    assert_eq!(Habits::parse(&habits.text()), habits);
    let sujo = format!("lixo\nabrir\tx/y\nopen\t\n{}", habits.text());
    assert_eq!(Habits::parse(&sujo), habits);
}

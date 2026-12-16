use std::fs;

use super::habit_file::HabitFile;
use crate::domain::open_habit::Habit;
use crate::ports::HabitStore;

#[test]
fn a_escolha_fica_salva_para_a_proxima_vez() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporária")
    };
    let file = dir.path().join("sparky/files-open");
    let store = HabitFile::new(file.clone());
    assert_eq!(store.recall("model/stl"), Ok(None));
    assert_eq!(store.remember("model/stl", Habit::Open), Ok(()));
    assert_eq!(store.remember("text/plain", Habit::Save), Ok(()));
    let outra = HabitFile::new(file.clone());
    assert_eq!(outra.recall("model/stl"), Ok(Some(Habit::Open)));
    assert_eq!(outra.recall("text/plain"), Ok(Some(Habit::Save)));
    assert!(fs::read_to_string(file).is_ok_and(|text| text.contains("open\tmodel/stl")));
}

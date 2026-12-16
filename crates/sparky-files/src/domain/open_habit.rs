use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    Open,
    Save,
}

impl Habit {
    fn label(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Save => "save",
        }
    }

    fn read(label: &str) -> Option<Self> {
        [Self::Open, Self::Save]
            .into_iter()
            .find(|habit| habit.label() == label)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Habits(BTreeMap<String, Habit>);

impl Habits {
    pub fn parse(text: &str) -> Self {
        let entries = text.lines().filter_map(|line| {
            let (habit, kind) = line.split_once('\t')?;
            let habit = Habit::read(habit)?;
            (!kind.is_empty()).then(|| (kind.to_owned(), habit))
        });
        Self(entries.collect())
    }

    pub fn text(&self) -> String {
        self.0
            .iter()
            .map(|(kind, habit)| format!("{}\t{kind}\n", habit.label()))
            .collect()
    }

    pub fn recall(&self, kind: &str) -> Option<Habit> {
        self.0.get(kind).copied()
    }

    pub fn remember(&mut self, kind: &str, habit: Habit) {
        self.0.insert(kind.to_owned(), habit);
    }
}

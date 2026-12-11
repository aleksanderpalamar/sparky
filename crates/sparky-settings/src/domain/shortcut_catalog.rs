#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Workspaces,
    Screenshot,
    System,
    Windows,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Workspaces => "shortcut-category-workspaces",
            Category::Screenshot => "shortcut-category-screenshot",
            Category::System => "shortcut-category-system",
            Category::Windows => "shortcut-category-windows",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Keys {
    Plain(&'static str),
    Arrows(&'static str),
}

pub struct Shortcut {
    pub category: Category,
    pub keys: Keys,
    pub label: &'static str,
    pub value: Option<u32>,
}

pub fn catalog() -> Vec<Shortcut> {
    let mut entries = workspaces();
    entries.push(plain(
        Category::Screenshot,
        "SUPER + PRINT",
        "shortcut-screenshot",
    ));
    entries.extend(system());
    entries.extend(windows());
    entries
}

fn workspaces() -> Vec<Shortcut> {
    const KEYS: [&str; 5] = [
        "SUPER + 1",
        "SUPER + 2",
        "SUPER + 3",
        "SUPER + 4",
        "SUPER + 5",
    ];
    KEYS.iter()
        .zip(1..)
        .map(|(keys, workspace)| Shortcut {
            value: Some(workspace),
            ..plain(Category::Workspaces, keys, "shortcut-workspace")
        })
        .collect()
}

fn system() -> Vec<Shortcut> {
    [
        ("SUPER + RETURN", "shortcut-terminal"),
        ("SUPER + Space", "shortcut-launcher"),
        ("SUPER + Esc", "shortcut-system-menu"),
        ("SUPER + SHIFT + F", "shortcut-files"),
        ("SUPER + ALT + Space", "shortcut-settings"),
    ]
    .into_iter()
    .map(|(keys, label)| plain(Category::System, keys, label))
    .collect()
}

fn windows() -> Vec<Shortcut> {
    let mut entries: Vec<Shortcut> = [
        ("SUPER + Q", "shortcut-close"),
        ("SUPER + J", "shortcut-split"),
        ("SUPER + T", "shortcut-floating"),
        ("SUPER + F", "shortcut-fullscreen"),
        ("SUPER + ALT + F", "shortcut-maximized"),
    ]
    .into_iter()
    .map(|(keys, label)| plain(Category::Windows, keys, label))
    .collect();
    entries.push(arrows("SUPER", "shortcut-focus"));
    entries.push(arrows("SUPER + SHIFT", "shortcut-move"));
    entries.push(plain(
        Category::Windows,
        "SUPER + SHIFT + 1...5",
        "shortcut-move-workspace",
    ));
    entries
}

fn plain(category: Category, keys: &'static str, label: &'static str) -> Shortcut {
    Shortcut {
        category,
        keys: Keys::Plain(keys),
        label,
        value: None,
    }
}

fn arrows(prefix: &'static str, label: &'static str) -> Shortcut {
    Shortcut {
        keys: Keys::Arrows(prefix),
        ..plain(Category::Windows, "", label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Header(Category),
    Entry(usize),
}

pub fn lines(entries: &[Shortcut]) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut current = None;
    for (index, entry) in entries.iter().enumerate() {
        if current != Some(entry.category) {
            lines.push(Line::Header(entry.category));
            current = Some(entry.category);
        }
        lines.push(Line::Entry(index));
    }
    lines
}

pub fn line_of(lines: &[Line], entry: usize) -> usize {
    lines
        .iter()
        .position(|line| *line == Line::Entry(entry))
        .unwrap_or_default()
}

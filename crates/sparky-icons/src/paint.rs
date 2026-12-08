use sparky_theme::{Mode, Palette, Rgb, TerminalPalette};

const BACK: f32 = 0.35;
const MARK: f32 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Background,
    Raised,
    Foreground,
    Dim,
    Muted,
    Accent,
    AccentBack,
    AccentMark,
    Ink,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
}

impl Role {
    pub const ALL: [Role; 15] = [
        Role::Background,
        Role::Raised,
        Role::Foreground,
        Role::Dim,
        Role::Muted,
        Role::Accent,
        Role::AccentBack,
        Role::AccentMark,
        Role::Ink,
        Role::Red,
        Role::Green,
        Role::Yellow,
        Role::Blue,
        Role::Magenta,
        Role::Cyan,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Role::Background => "@background@",
            Role::Raised => "@raised@",
            Role::Foreground => "@foreground@",
            Role::Dim => "@dim@",
            Role::Muted => "@muted@",
            Role::Accent => "@accent@",
            Role::AccentBack => "@accent-back@",
            Role::AccentMark => "@accent-mark@",
            Role::Ink => "@ink@",
            Role::Red => "@red@",
            Role::Green => "@green@",
            Role::Yellow => "@yellow@",
            Role::Blue => "@blue@",
            Role::Magenta => "@magenta@",
            Role::Cyan => "@cyan@",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paint {
    palette: Palette,
    ansi: [Rgb; 16],
}

impl Paint {
    pub fn new(palette: &Palette, terminal: &TerminalPalette) -> Self {
        Self {
            palette: *palette,
            ansi: terminal.ansi,
        }
    }

    pub fn color(&self, role: Role) -> Rgb {
        let palette = &self.palette;
        match role {
            Role::Background => palette.background,
            Role::Raised => palette.lighter_background,
            Role::Foreground => palette.foreground,
            Role::Dim => palette.dark_foreground,
            Role::Muted => palette.muted,
            Role::Accent => palette.accent,
            Role::AccentBack => blend(palette.accent, palette.background, BACK),
            Role::AccentMark => blend(palette.accent, palette.background, MARK),
            Role::Ink => match palette.mode {
                Mode::Dark => palette.foreground,
                Mode::Light => palette.background,
            },
            Role::Red => self.ansi[1],
            Role::Green => self.ansi[2],
            Role::Yellow => self.ansi[3],
            Role::Blue => self.ansi[4],
            Role::Magenta => self.ansi[5],
            Role::Cyan => self.ansi[6],
        }
    }

    pub fn fill(&self, template: &str) -> String {
        Role::ALL.iter().fold(template.to_owned(), |text, role| {
            text.replace(role.token(), &self.color(*role).hex())
        })
    }
}

pub fn blend(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let channel = |a: u8, b: u8| {
        let value = f32::from(a) + (f32::from(b) - f32::from(a)) * amount;
        value.round().clamp(0.0, 255.0) as u8
    };
    Rgb::new(
        channel(from.red, to.red),
        channel(from.green, to.green),
        channel(from.blue, to.blue),
    )
}

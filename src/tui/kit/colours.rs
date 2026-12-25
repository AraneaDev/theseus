// AraneaDev UI kit 0.3.0, a copy from aranea-marketplace/ui-kit. Do not edit it here.
// Made from tokens.json by `npm run generate:ui-kit`. Change that file instead.
#![allow(dead_code)]

use ratatui::style::Color;

/// A colour for every role of the AraneaDev house style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colours {
    pub text: Color,
    pub quiet: Color,
    pub quiet_selected: Color,
    pub accent: Color,
    pub second: Color,
    pub good: Color,
    pub look: Color,
    pub wrong: Color,
    pub panel: Color,
    pub selected: Color,
    pub raised: Color,
    pub sunken: Color,
    pub stripe: Color,
    pub line: Color,
    pub added: Color,
    pub removed: Color,
}

pub const DARK: Colours = Colours {
    text: Color::Rgb(237, 243, 246),
    quiet: Color::Rgb(139, 150, 166),
    quiet_selected: Color::Rgb(163, 184, 176),
    accent: Color::Rgb(59, 255, 158),
    second: Color::Rgb(184, 168, 255),
    good: Color::Rgb(59, 255, 158),
    look: Color::Rgb(229, 192, 123),
    wrong: Color::Rgb(255, 107, 128),
    panel: Color::Rgb(25, 29, 38),
    selected: Color::Rgb(22, 53, 45),
    raised: Color::Rgb(34, 42, 53),
    sunken: Color::Rgb(16, 20, 26),
    stripe: Color::Rgb(21, 24, 29),
    line: Color::Rgb(51, 59, 67),
    added: Color::Rgb(18, 48, 31),
    removed: Color::Rgb(58, 26, 32),
};

pub const LIGHT: Colours = Colours {
    text: Color::Rgb(8, 9, 11),
    quiet: Color::Rgb(90, 101, 114),
    quiet_selected: Color::Rgb(90, 101, 114),
    accent: Color::Rgb(0, 116, 74),
    second: Color::Rgb(91, 63, 224),
    good: Color::Rgb(0, 116, 74),
    look: Color::Rgb(138, 90, 0),
    wrong: Color::Rgb(171, 43, 63),
    panel: Color::Rgb(241, 244, 246),
    selected: Color::Rgb(217, 242, 230),
    raised: Color::Rgb(230, 235, 239),
    sunken: Color::Rgb(233, 238, 241),
    stripe: Color::Rgb(248, 250, 251),
    line: Color::Rgb(197, 207, 213),
    added: Color::Rgb(223, 245, 232),
    removed: Color::Rgb(251, 227, 230),
};

pub const DARK256: Colours = Colours {
    text: Color::Indexed(255),
    quiet: Color::Indexed(245),
    quiet_selected: Color::Indexed(250),
    accent: Color::Indexed(85),
    second: Color::Indexed(147),
    good: Color::Indexed(85),
    look: Color::Indexed(180),
    wrong: Color::Indexed(204),
    panel: Color::Indexed(235),
    selected: Color::Indexed(23),
    raised: Color::Indexed(236),
    sunken: Color::Indexed(233),
    stripe: Color::Indexed(234),
    line: Color::Indexed(238),
    added: Color::Indexed(22),
    removed: Color::Indexed(52),
};

pub const BASIC: Colours = Colours {
    text: Color::Reset,
    quiet: Color::DarkGray,
    quiet_selected: Color::Reset,
    accent: Color::LightGreen,
    second: Color::LightMagenta,
    good: Color::LightGreen,
    look: Color::Yellow,
    wrong: Color::LightRed,
    panel: Color::Reset,
    selected: Color::Reset,
    raised: Color::Reset,
    sunken: Color::Reset,
    stripe: Color::Reset,
    line: Color::DarkGray,
    added: Color::Reset,
    removed: Color::Reset,
};

/// The mark of each tool, two cells wide.
pub mod marks {
    pub const ARGOS: &str = "眼";
    pub const ARIADNE: &str = "測";
    pub const CASSANDRA: &str = "警";
    pub const KANON: &str = "規";
    pub const KNOSSOS: &str = "宮";
    pub const MINOS: &str = "記";
    pub const NEKYIA: &str = "憶";
    pub const THESEUS: &str = "試";
    pub const TIMESTAMPS: &str = "時";
}

/// The sign of each state.
pub mod signs {
    pub const NEUTRAL: &str = "●";
    pub const FINE: &str = "●";
    pub const LOOK: &str = "▲";
    pub const WRONG: &str = "✕";
}

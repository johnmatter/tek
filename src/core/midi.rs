use crate::core::*;

pub type PhraseData =
    BTreeMap<usize, Vec<MidiMessage>>;

pub type MIDIMessage =
    Vec<u8>;

pub type MIDIChunk =
    [Option<Vec<MIDIMessage>>];

pub const KEY_WHITE: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier: ::ratatui::style::Modifier::empty(),
    sub_modifier: ::ratatui::style::Modifier::empty(),
};

pub const KEY_BLACK: Style = Style {
    fg: Some(Color::Black),
    bg: None,
    underline_color: None,
    add_modifier: ::ratatui::style::Modifier::empty(),
    sub_modifier: ::ratatui::style::Modifier::empty(),
};

pub const KEY_STYLE: [Style;12] = [
    KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
    KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE, KEY_BLACK, KEY_WHITE,
];

pub const KEYS_VERTICAL: [&'static str; 6] = [
    "▄", "▄", "█", "▀", "▀", "▀",
];


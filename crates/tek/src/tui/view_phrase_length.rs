use crate::*;

render!(|self: PhraseLength|{
    let bars  = ||self.bars_string();
    let beats = ||self.beats_string();
    let ticks = ||self.ticks_string();
    row!(move|add|match self.focus {
        None =>
            add(&row!([" ", bars(), "B", beats(), "b", ticks(), "T"])),
        Some(PhraseLengthFocus::Bar) =>
            add(&row!(["[", bars(), "]", beats(), "b", ticks(), "T"])),
        Some(PhraseLengthFocus::Beat) =>
            add(&row!([" ", bars(), "[", beats(), "]", ticks(), "T"])),
        Some(PhraseLengthFocus::Tick) =>
            add(&row!([" ", bars(), "B", beats(), "[", ticks(), "]"])),
    })
});

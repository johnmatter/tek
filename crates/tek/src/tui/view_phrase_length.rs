use crate::*;

render!(|self:PhraseLength|{
    let bars  = ||self.bars_string();
    let beats = ||self.beats_string();
    let ticks = ||self.ticks_string();
    row!(|add|(match self.focus {
        None =>
            add(&row!(" ", bars(), "B", beats(), "b", ticks(), "T")),
        Some(PhraseLengthFocus::Bar) =>
            add(&row!("[", bars(), "]", beats(), "b", ticks(), "T")),
        Some(PhraseLengthFocus::Beat) =>
            add(&row!(" ", bars(), "[", beats(), "]", ticks(), "T")),
        Some(PhraseLengthFocus::Tick) =>
            add(&row!(" ", bars(), "B", beats(), "[", ticks(), "]")),
    }))
    //Layers::new(move|add|{
        //match self.focus {
            //None => add(&row!(
                //" ", self.bars_string(),
                //".", self.beats_string(),
                //".", self.ticks_string(),
                //" "
            //)),
            //Some(PhraseLengthFocus::Bar) => add(&row!(
                //"[", self.bars_string(),
                //"]", self.beats_string(),
                //".", self.ticks_string(),
                //" "
            //)),
            //Some(PhraseLengthFocus::Beat) => add(&row!(
                //" ", self.bars_string(),
                //"[", self.beats_string(),
                //"]", self.ticks_string(),
                //" "
            //)),
            //Some(PhraseLengthFocus::Tick) => add(&row!(
                //" ", self.bars_string(),
                //".", self.beats_string(),
                //"[", self.ticks_string(),
                //"]"
            //)),
        //}
    //})
});

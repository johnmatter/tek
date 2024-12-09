use crate::*;

render!(|self:PhraseLength|{
    let bars  = self.bars_string().as_str();
    let beats = self.beats_string().as_str();
    let ticks = self.ticks_string().as_str();
    Tui::reduce(match self.focus {
        None =>
            [" ", bars, "B", beats, "b", ticks, "T"],
        Some(PhraseLengthFocus::Bar) =>
            ["[", bars, "]", beats, "b", ticks, "T"],
        Some(PhraseLengthFocus::Beat) =>
            [" ", bars, "[", beats, "]", ticks, "T"],
        Some(PhraseLengthFocus::Tick) =>
            [" ", bars, "B", beats, "[", ticks, "]"],
    }.iter(), Tui::to_east)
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

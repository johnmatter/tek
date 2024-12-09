use crate::{*, tui::TransportTui};

impl Render<Tui> for TransportTui {
    fn min_size (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportView::from(self).min_size(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        TransportView::from(self).render(to)
    }
}

pub struct TransportView {
    pub(crate) state:    Option<TransportState>,
    pub(crate) selected: Option<TransportFocus>,
    pub(crate) focused:  bool,
    pub(crate) bpm:      f64,
    pub(crate) sync:     f64,
    pub(crate) quant:    f64,
    pub(crate) beat:     String,
    pub(crate) msu:      String,
}

render!(|self: TransportView|{
    let Self { state, .. } = self;// selected, focused, bpm, sync, quant, beat, msu, } = self;
    let world = Tui::to_east("│World    ", Tui::to_east(format!("│0 (0)"),      //sample(chunk)
        Tui::to_east(format!("│00m00s000u"), /*msu*/ format!("│00B 0b 00/00"), /*bbt*/)));
    let timer = Tui::either(
        *state == Some(TransportState::Rolling),
        Tui::to_south(
            Tui::to_east("│",
            Tui::to_east(Tui::fg(Color::Rgb(0, 255, 0), "▶ PLAYING"),
            Tui::to_east("│0 (0)",
            Tui::to_east("│00m00s000u", "│00B 0b 00/00")))),

            Tui::to_east("│Now      ",
            Tui::to_east("│0 (0)",
            Tui::to_east("│00m00s000u", "│00B 0b 00/00")))
        ),
        Tui::to_south(
            Tui::to_east("│", Tui::fg(Color::Rgb(255, 128, 0), "⏹ STOPPED")),
            ""
        )
    );
    Tui::bg(Color::Rgb(40, 50, 30), Tui::fill_x(Tui::to_south(world, timer)))
});
            //)?;
        //match *state {
            //Some(TransportState::Rolling)  => {
                //add(&row!(
                    //"│",
                    //TuiStyle::fg("▶ PLAYING", Color::Rgb(0, 255, 0)),
                    //format!("│0 (0)"),
                    //format!("│00m00s000u"),
                    //format!("│00B 0b 00/00")
                //))?;
                //add(&row!("│Now      ", row!(
                    //format!("│0 (0)"),      //sample(chunk)
                    //format!("│00m00s000u"), //msu
                    //format!("│00B 0b 00/00"), //bbt
                //)))?;
            //},
            //_ => {
                //add(&row!("│", TuiStyle::fg("⏹ STOPPED", Color::Rgb(255, 128, 0))))?;
                //add(&"")?;
            //}
        //}
        //Ok(())
    //}).fill_x().bg(Color::Rgb(40, 50, 30))
//});

impl<'a, T: HasClock> From<&'a T> for TransportView where Option<TransportFocus>: From<&'a T> {
    fn from (state: &'a T) -> Self {
        let selected = state.into();
        Self {
            selected,
            focused: selected.is_some(),
            state:   Some(state.clock().transport.query_state().unwrap()),
            bpm:     state.clock().bpm().get(),
            sync:    state.clock().sync.get(),
            quant:   state.clock().quant.get(),
            beat:    state.clock().playhead.format_beat(),
            msu:     state.clock().playhead.usec.format_msu(),
        }
    }
}

impl From<&TransportTui> for Option<TransportFocus> {
    fn from (state: &TransportTui) -> Self {
        Some(state.focus.inner())
    }
}

impl From<&SequencerTui> for Option<TransportFocus> {
    fn from (state: &SequencerTui) -> Self {
        match state.focus.inner() {
            SequencerFocus::Transport(focus) => Some(focus),
            _ => None
        }
    }
}

impl From<&ArrangerTui> for Option<TransportFocus> {
    fn from (state: &ArrangerTui) -> Self {
        match state.focus.inner() {
            ArrangerFocus::Transport(focus) => Some(focus),
            _ => None
        }
    }
}

struct Field(&'static str, String);

render!(|self: Field|{
    Tui::to_east("│", Tui::to_east(
        Tui::bold(true, self.0),
        Tui::bg(Color::Rgb(0, 0, 0), self.1.as_str()),
    ))
});

        //row!(
            ////selected.wrap(TransportFocus::PlayPause, &play_pause.fixed_xy(10, 3)),
            //row!(
                //col!(
                    //Field("SR  ", format!("192000")),
                    //Field("BUF ", format!("1024")),
                    //Field("LEN ", format!("21300")),
                    //Field("CPU ", format!("00.0%"))
                //),
                //col!(
                    //Field("PUL ", format!("000000000")),
                    //Field("PPQ ", format!("96")),
                    //Field("BBT ", format!("00B0b00p"))
                //),
                //col!(
                    //Field("SEC ", format!("000000.000")),
                    //Field("BPM ", format!("000.000")),
                    //Field("MSU ", format!("00m00s00u"))
                //),
            //),
            //selected.wrap(TransportFocus::Bpm, &Outset::X(1u16, {
                //row! {
                    //"BPM ",
                    //format!("{}.{:03}", *bpm as usize, (bpm * 1000.0) % 1000.0) 
                //}
            //})),
            //selected.wrap(TransportFocus::Sync, &Outset::X(1u16, row! {
                //"SYNC ", pulses_to_name(*sync as usize)
            //})),
            //selected.wrap(TransportFocus::Quant, &Outset::X(1u16, row! {
                //"QUANT ", pulses_to_name(*quant as usize)
            //})),
            //selected.wrap(TransportFocus::Clock, &{
                //row!("B" , beat.as_str(), " T", msu.as_str()).outset_x(1)
            //}).align_e().fill_x(),
        //).fill_x().bg(Color::Rgb(40, 50, 30))

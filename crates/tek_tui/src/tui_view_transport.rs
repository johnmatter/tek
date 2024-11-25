use crate::*;

impl Widget for TransportTui {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportView::from(self).layout(to)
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

impl Content for TransportView {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let Self { state, selected, focused, bpm, sync, quant, beat, msu, } = self;
        row!(
            selected.wrap(TransportFocus::PlayPause, &Styled(
                None,
                match *state {
                    Some(TransportState::Rolling)  => "▶ PLAYING",
                    Some(TransportState::Starting) => "READY ...",
                    Some(TransportState::Stopped)  => "⏹ STOPPED",
                    _ => "???",
                }
            ).min_xy(11, 2).push_x(1)),
            selected.wrap(TransportFocus::Bpm, &Outset::X(1u16, {
                row! {
                    "BPM ",
                    format!("{}.{:03}", *bpm as usize, (bpm * 1000.0) % 1000.0) 
                }
            })),
            selected.wrap(TransportFocus::Quant, &Outset::X(1u16, row! {
                "QUANT ", pulses_to_name(*quant as usize)
            })),
            selected.wrap(TransportFocus::Sync, &Outset::X(1u16, row! {
                "SYNC ", pulses_to_name(*sync as usize)
            })),
            selected.wrap(TransportFocus::Clock, &{
                row!("B" , beat.as_str(), " T", msu.as_str()).outset_x(1)
            }).align_e().fill_x(),
        ).fill_x().bg(Color::Rgb(40, 50, 30))
    }
}

impl<'a, T> From<&'a T> for TransportView
where
    T: ClockApi,
    Option<TransportFocus>: From<&'a T>
{
    fn from (state: &'a T) -> Self {
        let selected = state.into();
        Self {
            selected,
            focused: selected.is_some(),
            state:   state.transport_state().read().unwrap().clone(),
            bpm:     state.bpm().get(),
            sync:    state.sync().get(),
            quant:   state.quant().get(),
            beat:    state.current().format_beat(),
            msu:     state.current().usec.format_msu(),
        }
    }
}

impl From<&TransportTui> for Option<TransportFocus> {
    fn from (state: &TransportTui) -> Self {
        match state.focus.inner() {
            AppFocus::Content(focus) => Some(focus),
            _ => None
        }
    }
}

impl From<&SequencerTui> for Option<TransportFocus> {
    fn from (state: &SequencerTui) -> Self {
        match state.focus.inner() {
            AppFocus::Content(SequencerFocus::Transport(focus)) => Some(focus),
            _ => None
        }
    }
}

impl From<&ArrangerTui> for Option<TransportFocus> {
    fn from (state: &ArrangerTui) -> Self {
        match state.focus.inner() {
            AppFocus::Content(ArrangerFocus::Transport(focus)) => Some(focus),
            _ => None
        }
    }
}

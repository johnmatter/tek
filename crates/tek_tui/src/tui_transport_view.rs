use crate::*;

impl Widget for TransportTui {
    type Engine = Tui;
    fn layout (&self, to: [u16;2]) -> Perhaps<[u16;2]> {
        TransportView(&self, Default::default()).layout(to)
    }
    fn render (&self, to: &mut TuiOutput) -> Usually<()> {
        TransportView(&self, Default::default()).render(to)
    }
}

pub struct TransportView<'a, T: TransportViewState>(pub &'a T);

pub trait TransportViewState: Send + Sync {
    fn focus (&self) -> TransportViewFocus;
    fn focused (&self) -> bool;
    fn transport_state (&self) -> Option<TransportState>;
    fn bpm_value (&self) -> f64;
    fn sync_value (&self) -> f64;
    fn format_beat (&self) -> String;
    fn format_msu (&self) -> String;
}

impl TransportViewState for TransportTui {
    fn focus (&self) -> TransportViewFocus {
        self.focus
    }
    fn focused (&self) -> bool {
        self.focused
    }
    fn transport_state (&self) -> Option<TransportState> {
        *self.playing().read().unwrap()
    }
    fn bpm_value (&self) -> f64 {
        self.bpm().get()
    }
    fn sync_value (&self) -> f64 {
        self.sync().get()
    }
    fn format_beat (&self) -> String {
        self.current().format_beat()
    }
    fn format_msu (&self) -> String {
        self.current().usec.format_msu()
    }
}

impl<'a, T: TransportViewState> Content for TransportView<'a, T> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let state = self.0;
        lay!(
            state.focus().wrap(state.focused(), TransportViewFocus::PlayPause, &Styled(
                None,
                match state.transport_state() {
                    Some(TransportState::Rolling)  => "▶ PLAYING",
                    Some(TransportState::Starting) => "READY ...",
                    Some(TransportState::Stopped)  => "⏹ STOPPED",
                    _ => unreachable!(),
                }
            ).min_xy(11, 2).push_x(1)).align_x().fill_x(),

            row!(
                state.focus().wrap(state.focused(), TransportViewFocus::Bpm, &Outset::X(1u16, {
                    let bpm = state.bpm_value();
                    row! { "BPM ", format!("{}.{:03}", bpm as usize, (bpm * 1000.0) % 1000.0) }
                })),
                //let quant = state.focus().wrap(state.focused(), TransportViewFocus::Quant, &Outset::X(1u16, row! {
                    //"QUANT ", ppq_to_name(state.0.quant as usize)
                //})),
                state.focus().wrap(state.focused(), TransportViewFocus::Sync, &Outset::X(1u16, row! {
                    "SYNC ",  pulses_to_name(state.sync_value() as usize)
                }))
            ).align_w().fill_x(),

            state.focus().wrap(state.focused(), TransportViewFocus::Clock, &{
                let time1 = state.format_beat();
                let time2 = state.format_msu();
                row!("B" ,time1.as_str(), " T", time2.as_str()).outset_x(1)
            }).align_e().fill_x(),

        ).fill_x().bg(Color::Rgb(40, 50, 30))
    }
}

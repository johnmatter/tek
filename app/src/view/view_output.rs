use crate::*;

pub(crate) fn view_outputs <'a, T, O> (
    w_mid:          u16,
    w_side:         u16,
    h_outputs:      u16,
    n_outputs:      usize,
    tracks_sizes:   impl (Fn() -> T) + Send + Sync,
    outputs_sizes:  impl (Fn() -> O) + Send + Sync,
    track_selected: Option<usize>,
    is_editing:     bool,
) -> impl Content<TuiOut> where
    T: TracksSizes<'a>,
    O: PortsSizes<'a>
{
    view_outputs_layout(
        view_output_nexts(w_mid, w_side, tracks_sizes),
        view_output_froms(w_mid, w_side, tracks_sizes),
        view_output_conns(w_mid, w_side, tracks_sizes, h_outputs, outputs_sizes),
        view_output_ports(w_mid, w_side, tracks_sizes, n_outputs, track_selected, is_editing)
    )
}

fn view_outputs_layout <'a, T, U, V, W> (
    nexts: T, froms: U, conns: V, outputs: W,
) -> impl Content<TuiOut> + use<'a, T, U, V, W> where
    T: Content<TuiOut> + 'a,
    U: Content<TuiOut> + 'a,
    V: Content<TuiOut> + 'a,
    W: Content<TuiOut> + 'a,
{
    Align::n(Bsp::s(Bsp::s(nexts, froms), Bsp::s(outputs, conns)))
}

fn view_output_nexts <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16, w_side: u16, tracks: U
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(2)
        .left(w_side, Align::ne("From:"))
        .middle(w_mid, per_track_top(w_mid, tracks, |_, _|Tui::bg(Reset,
            Align::c(Bsp::s(" ------ ", OctaveVertical::default())))))
}

fn view_output_froms <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid: u16, w_side: u16, tracks: U
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(2)
        .left(w_side, Align::ne("Next:"))
        .middle(w_mid, per_track_top(w_mid, tracks, |t, track|Either(
            track.player.next_clip.is_some(),
            Thunk::new(||Tui::bg(Reset, format!("{:?}",
                track.player.next_clip.as_ref()
                    .map(|(moment, clip)|clip.as_ref()
                        .map(|clip|clip.read().unwrap().name.clone()))
                    .flatten().as_ref()))),
            Thunk::new(||Tui::bg(Reset, " ------ ")))))
}

fn view_output_conns <'a, T, U, V, W> (
    w_mid: u16, w_side: u16, tracks: U, height: u16, outputs: W
) -> impl Content<TuiOut> + use<'a, T, U, V, W> where
    T: PortsSizes<'a>, U: Fn()->T + Send + Sync + 'a,
    V: PortsSizes<'a>, W: Fn()->T + Send + Sync + 'a,
{
    Tryptich::top(height)
        .left(w_side, io_ports(Tui::g(224), Tui::g(32), outputs))
        .middle(w_mid, per_track_top(w_mid, tracks, |_, t|{
            io_conns(t.color.dark.rgb, t.color.darker.rgb, outputs)
        }))
}

fn view_output_ports <'a, T, U> (
    w_mid:          u16,
    w_side:         u16,
    tracks_sizes:   U,
    port_count:     usize,
    selected_track: Option<usize>,
    editing:        bool,
) -> impl Content<TuiOut> + use<'a, T, U> where
    T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a
{
    Tryptich::top(1)
        .left(w_side,  button_3("o", "midi outs", format!("{port_count}"), editing))
        .right(w_side, button_2("O", "add midi out", editing))
        .middle(w_mid, per_track_top(w_mid, tracks_sizes, move|i, t|{
            let mute = false;
            let solo = false;
            let mute = if mute { White } else { t.color.darkest.rgb };
            let solo = if solo { White } else { t.color.darkest.rgb };
            let bg_1 = if selected_track == Some(i) { t.color.light.rgb } else { t.color.base.rgb };
            let bg_2 = if i > 0 { t.color.base.rgb } else { Reset };
            let mute = Tui::fg_bg(mute, bg_1, "Play ");
            let solo = Tui::fg_bg(solo, bg_1, "Solo ");
            wrap(bg_1, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(mute, solo))))
        }))
}

#[cfg(test)] #[test] fn test_view_outputs () {
    let mut output = TuiOut::default();
    output.area[2] = 9;
    output.area[3] = 9;

    Content::render(&view_outputs(), &mut output);
}

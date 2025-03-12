use crate::*;

pub(crate) fn view_inputs <'a, T, I> (
    w_mid:          u16,
    w_side:         u16,
    h_inputs:       u16,
    n_inputs:       usize,
    tracks_sizes:   impl (Fn() -> T) + Send + Sync,
    inputs_sizes:   impl (Fn() -> I) + Send + Sync,
    track_selected: Option<usize>,
    is_editing:     bool,
) -> impl Content<TuiOut> where
    T: TracksSizes<'a>,
    I: PortsSizes<'a>
{
    view_inputs_layout(
        view_input_intos(w_mid, w_side, tracks_sizes),
        view_input_routes(w_mid, w_side, tracks_sizes, h_inputs, inputs_sizes),
        view_input_ports(w_mid, w_side, tracks_sizes, n_inputs, track_selected, is_editing)
    )
}

fn view_inputs_layout <'a, T, U, V> (
    intos: T, routes: U, ports: V,
) -> impl Content<TuiOut> + use<'a, T, U, V> where
    T: Content<TuiOut> + 'a,
    U: Content<TuiOut> + 'a,
    V: Content<TuiOut> + 'a,
{
    Bsp::s(Bsp::s(routes, ports), intos)
}

fn view_input_intos <'a, T, U> (
    w_mid: u16, w_side: u16, tracks: U,
) -> impl Content<TuiOut> + use<'a, T, U> where
    T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a,
{
    Tryptich::top(2)
        .left(w_side, Bsp::s(Align::e("Input:"), Align::e("Into:")))
        .middle(w_mid, per_track_top(w_mid, tracks, |_, _|Tui::bg(Reset,
            Align::c(Bsp::s(OctaveVertical::default(), " ------ ")))))
}

fn view_input_routes <'a, T, U, V, W> (
    w_mid: u16, w_side: u16, tracks: U, height: u16, inputs: W
) -> impl Content<TuiOut> + use<'a, T, U, V, W> where
    T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a,
    V: PortsSizes<'a>,  W: Fn()->T + Send + Sync + 'a,
{
    Tryptich::top(height)
        .left(w_side, io_ports(Tui::g(224), Tui::g(32), inputs))
        .middle(w_mid, per_track_top(w_mid, tracks, move|_, &Track { color, .. }|{
            io_conns(color.dark.rgb, color.darker.rgb, inputs)
        }))
}

fn view_input_ports <'a, T: TracksSizes<'a>, U: Fn()->T + Send + Sync + 'a> (
    w_mid:          u16,
    w_side:         u16,
    tracks:         U,
    port_count:     usize,
    selected_track: Option<usize>,
    editing:        bool,
) -> impl Content<TuiOut> + use<'a, T, U> {
    Tryptich::top(1)
        .left(w_side,  button_3("i", "midi ins", format!("{port_count}"), editing))
        .right(w_side, button_2("I", "add midi in", editing))
        .middle(w_mid, per_track_top(w_mid, tracks, move|t, track|{
            let rec = track.player.recording;
            let mon = track.player.monitoring;
            let rec = if rec { White } else { track.color.darkest.rgb };
            let mon = if mon { White } else { track.color.darkest.rgb };
            let bg  = if selected_track == Some(t) {
                track.color.light.rgb
            } else {
                track.color.base.rgb
            };
            //let bg2 = if t > 0 { track.color.base.rgb } else { Reset };
            wrap(bg, Tui::g(224), Tui::bold(true, Fill::x(Bsp::e(
                Tui::fg_bg(rec, bg, "Rec  "),
                Tui::fg_bg(mon, bg, "Mon  "),
            ))))
        }))
}

#[cfg(test)] #[test] fn test_view_inputs () {
    let mut output = TuiOut::default();
    output.area[2] = 9;
    output.area[3] = 9;

    Content::render(&view_inputs(), &mut output);
}

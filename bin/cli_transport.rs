include!("./lib.rs");

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let name   = "tek_transport";
    let engine = Tui::new()?;
    let state  = JackConnection::new(name)?
        .activate_with(|jack|TransportTui::try_from(jack))?;
    engine.run(&state)
}

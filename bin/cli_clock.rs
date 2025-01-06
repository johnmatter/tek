include!("./lib.rs");

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let name = "tek_transport";
    Tui::new()?.run(&JackConnection::new(name)?
        .activate_with(|jack|TransportTui::new(jack))?)
}

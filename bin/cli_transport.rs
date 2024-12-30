include!("./lib.rs");

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let name = "tek_transport";
    Tui::run(JackConnection::new(name)?.activate_with(|jack|{
        TransportTui::try_from(jack)
    })?)?;
    Ok(())
}

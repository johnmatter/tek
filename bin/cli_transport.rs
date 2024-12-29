include!("./lib.rs");

/// Application entrypoint.
pub fn main () -> Usually<()> {
    let name = self.name.as_deref().unwrap_or("tek_transport");
    Tui::run(JackConnection::new(name)?.activate_with(|jack|{
        TransportTui::try_from(jack)
    })?)?;
    Ok(())
}

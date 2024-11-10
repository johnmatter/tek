include!("lib.rs");
/// Application entrypoint.
pub fn main () -> Usually<()> {
    Tui::run(JackClient::new("tek_transport")?.activate_with(|jack|{
        let mut transport = TransportView::new(jack, None);
        transport.focused = true;
        Ok(transport)
    })?)?;
    Ok(())
}

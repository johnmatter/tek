#![allow(unused)]
#![allow(clippy::unit_arg)]
include!("../lib.rs");
/// Application entrypoint.
pub fn main () -> Usually<()> {
    Tui::run(JackClient::new("tek_transport")?.activate_with(|jack|{
        TransportTui::try_from(jack)
    })?)?;
    Ok(())
}

use tek_api::JackActivate;
use tek_core::{*, clap::{self, Parser}};

/// Application entrypoint.
pub fn main () -> Usually<()> {
    Tui::run(JackClient::new("tek_transport")?.activate_with(|jack|{
        tek_tui::TransportTui::try_from(jack)
    })?)?;
    Ok(())
}

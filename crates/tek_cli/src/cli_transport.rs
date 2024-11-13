use tek_core::clap::{self, Parser};

/// Application entrypoint.
pub fn main () -> Usually<()> {
    Tui::run(JackClient::new("tek_transport")?.activate_with(TransportApp::try_from)?)?
    Ok(())
}

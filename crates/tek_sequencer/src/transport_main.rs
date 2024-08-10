include!("lib.rs");
/// Application entrypoint.
pub fn main () -> Usually<()> {
    run(TransportToolbar::standalone()?)?;
    Ok(())
}

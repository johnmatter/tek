/// Application entrypoint.
pub fn main () -> Usually<()> {
    run(Arc::new(RwLock::new(TransportToolbar::standalone())))?;
    Ok(())
}

use crate::*;

/// Global modal dialog
pub static MODAL: Lazy<Arc<Mutex<Option<Box<dyn Exit>>>>> =
    Lazy::new(||Arc::new(Mutex::new(None)));

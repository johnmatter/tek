use crate::*;

/// A plugin device.
pub struct Plugin<E> {
    _engine:      PhantomData<E>,
    /// JACK client handle (needs to not be dropped for standalone mode to work).
    pub jack:     Arc<RwLock<JackClient>>,
    pub name:     String,
    pub path:     Option<String>,
    pub plugin:   Option<PluginKind>,
    pub selected: usize,
    pub mapping:  bool,
    pub ports:    JackPorts,
}

impl<E> Plugin<E> {
    /// Create a plugin host device.
    pub fn new (
        jack: &Arc<RwLock<JackClient>>,
        name: &str,
    ) -> Usually<Self> {
        Ok(Self {
            _engine:    Default::default(),
            jack:       jack.clone(),
            name:       name.into(),
            path:       None,
            plugin:     None,
            selected:   0,
            mapping:    false,
            ports:      JackPorts::default()
        })
    }
}

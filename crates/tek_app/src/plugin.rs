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

impl<E: Engine> Plugin<E> {
    pub fn new_lv2 (
        jack: &Arc<RwLock<JackClient>>,
        name: &str,
        path: &str,
    ) -> Usually<JackDevice<E>> {
        let plugin = LV2Plugin::new(path)?;
        jack_from_lv2(name, &plugin.plugin)?.run(|ports|Box::new(Self {
            _engine:    Default::default(),
            jack:       jack.clone(),
            name:       name.into(),
            path:       Some(String::from(path)),
            plugin:     Some(PluginKind::LV2(plugin)),
            selected:   0,
            mapping:    false,
            ports
        }))
    }
}

/// Supported plugin formats.
pub enum PluginKind {
    LV2(LV2Plugin),
    VST2 {
        instance: ::vst::host::PluginInstance
    },
    VST3,
}

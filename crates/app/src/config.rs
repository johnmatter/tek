use crate::*;
use xdg::BaseDirectories;

/// Configurations
#[derive(Default, Debug)]
pub struct Configurations {
    pub dirs:    BaseDirectories,
    pub modules: Arc<RwLock<std::collections::BTreeMap<Arc<str>, Arc<str>>>>,
    pub current: Option<Configuration>
}

/// Configuration
#[derive(Default, Debug)]
pub struct Configuration {
    /// Path of configuration entrypoint
    pub path: std::path::PathBuf,
    /// Name of configuration
    pub name: Option<Arc<str>>,
    /// Description of configuration
    pub info: Option<Arc<str>>,
    /// View definition
    pub view: Arc<str>,
    // Input keymap
    pub keys: EventMap<TuiEvent, AppCommand>,
}

macro_rules! dsl_for_each (($dsl:expr => |$head:ident|$body:expr)=>{
    let mut dsl:   Arc<str>         = $dsl.src().into();
    let mut $head: Option<Arc<str>> = dsl.head()?.map(Into::into);
    let mut tail:  Option<Arc<str>> = dsl.tail()?.map(Into::into);
    loop {
        if let Some($head) = $head {
            $body;
        } else {
            break
        }
        if let Some(next) = tail {
            $head = next.head()?.map(Into::into);
            tail  = next.tail()?.map(Into::into);
        } else {
            break
        }
    }
});

impl Configurations {
    const DEFAULT_TEMPLATES: &'static str = include_str!("../../../config/templates.edn");
    const DEFAULT_BINDINGS:  &'static str = include_str!("../../../config/bindings.edn");
    pub fn init () -> Usually<Self> {
        let mut dirs = BaseDirectories::with_profile("tek", "v0");
        let mut cfgs = Self { dirs, ..Default::default() };
        cfgs.init_file("templates.edn", Self::DEFAULT_TEMPLATES)?;
        cfgs.load_file("templates.edn", |head|{ Ok(()) })?;
        cfgs.init_file("bindings.edn", Self::DEFAULT_BINDINGS)?;
        cfgs.load_file("bindings.end", |head|{ Ok(()) })?;
        Ok(cfgs)
    }
    fn init_file (&mut self, path: &str, val: &str) -> Usually<()> {
        if self.dirs.find_config_file("templates.edn").is_none() {
            std::fs::write(self.dirs.place_config_file("templates.edn")?, Self::DEFAULT_TEMPLATES);
        }
        Ok(())
    }
    fn load_file (&mut self, path: &str, mut each: impl FnMut(&Arc<str>)->Usually<()> ) -> Usually<()> {
        Ok(if let Some(path) = self.dirs.find_config_file("templates.edn") {
            dsl_for_each!(std::fs::read_to_string(path)?.as_str() => |dsl|each(&dsl));
        } else {
            return Err(format!("{path}: not found").into())
        }) 
    }
}

impl Configuration {
    fn load_template (&mut self, dsl: impl Dsl) -> Usually<&mut Self> {
        dsl_for_each!(dsl => |dsl|match () {
            _ if let Some(exp) = dsl.exp()? => match exp.head()?.key()? {
                Some("name") => match exp.tail()?.text()? {
                    Some(name) => self.name = Some(name.into()),
                    _ => return Err(format!("missing name definition").into())
                },
                Some("info") => match exp.tail()?.text()? {
                    Some(info) => self.info = Some(info.into()),
                    _ => return Err(format!("missing info definition").into())
                },
                Some("bind") => match exp.tail()? {
                    Some(keys) => self.keys = EventMap::from_dsl(&mut &keys)?,
                    _ => return Err(format!("missing keys definition").into())
                },
                Some("view") => match exp.tail()? {
                    Some(tail) => self.view = tail.src().into(),
                    _ => return Err(format!("missing view definition").into())
                },
                dsl => return Err(format!("unexpected: {dsl:?}").into())
            },

            _ => return Err(format!("unexpected: {dsl:?}").into())
        });
        Ok(self)
    }
    fn load_binding (&mut self, dsl: impl Dsl) -> Usually<&mut Self> {
        todo!();
        Ok(self)
    }
}

fn unquote (x: &str) -> &str {
    let mut chars = x.chars();
    chars.next();
    //chars.next_back();
    chars.as_str()
}

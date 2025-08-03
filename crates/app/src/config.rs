use crate::*;
use xdg::BaseDirectories;
/// Configuration
#[derive(Default, Debug)]
pub struct Configurations {
    pub dirs:     BaseDirectories,
    pub current:  Option<Profile>,
    pub profiles: Arc<RwLock<std::collections::BTreeMap<Arc<str>, Profile>>>,
    pub bindings: Arc<RwLock<std::collections::BTreeMap<Arc<str>, Arc<str>>>>,
}
/// Profile
#[derive(Default, Debug)]
pub struct Profile {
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
impl Profile {
    fn from_dsl (dsl: impl Dsl) -> Usually<Self> {
        let mut profile = Self { ..Default::default() };
        dsl.each(|dsl|{
            let head = dsl.head();
            let exp  = dsl.exp();
            Ok(if exp.head().key() == Ok(Some("name")) {
                profile.name = Some(exp.tail()?.unwrap_or_default().into());
            } else if exp.head().key() == Ok(Some("info")) {
                profile.info = Some(exp.tail()?.unwrap_or_default().into());
            })
        })?;
        Ok(profile)
    }
}
impl Configurations {
    const PROFILES: &'static str = "profiles.edn";
    const BINDINGS: &'static str = "bindings.edn";
    const DEFAULT_PROFILES: &'static str = include_str!("../../../config/profiles.edn");
    const DEFAULT_BINDINGS: &'static str = include_str!("../../../config/bindings.edn");
    pub fn init () -> Usually<Self> {
        let mut dirs = BaseDirectories::with_profile("tek", "v0");
        let mut cfgs = Self { dirs, ..Default::default() };
        cfgs.init_file(Self::PROFILES, Self::DEFAULT_PROFILES)?;
        cfgs.load_file(Self::PROFILES, |cfgs, dsl|{
            Ok(if dsl.exp().head().key() == Ok(Some("module")) {
                let exp  = dsl.exp()?;
                let tail = exp.tail()?;
                let head = tail.head()?;
                if let Some(id) = head.sym()? {
                    cfgs.profiles.write().unwrap().insert(
                        id.into(),
                        Profile::from_dsl(tail.tail()?)?
                    );
                }
            } else {
                return Err("unexpected: {exp:?}".into());
            })
        })?;
        //cfgs.init_file(Self::BINDINGS, Self::DEFAULT_BINDINGS)?;
        //cfgs.load_file(Self::BINDINGS, |cfgs, dsl|Ok(
            //if let Some(exp) = dsl.head()?.exp()? && exp.head()?.key()? == Some("module") {
                //let name = exp.tail()?.head()?.unwrap_or_default().into();
                //println!("name = {name}");
                //let body = exp.tail()?.tail()?.unwrap_or_default().into();
                //println!("body = {body}");
                //cfgs.bindings.write().unwrap().insert(name, body);
            //} else {
                //return Err("unexpected: {exp:?}".into());
            //}
        //))?;
        println!("{cfgs:#?}");
        Ok(cfgs)
    }
    fn init_file (&mut self, path: &str, val: &str) -> Usually<()> {
        if self.dirs.find_config_file(path).is_none() {
            std::fs::write(self.dirs.place_config_file("profiles.edn")?, Self::DEFAULT_PROFILES);
        }
        Ok(())
    }
    fn load_file (
        &mut self,
        path: &str,
        mut each: impl FnMut(&mut Self, &str)->Usually<()>
    ) -> Usually<()> {
        Ok(if let Some(path) = self.dirs.find_config_file(path) {
            let src = std::fs::read_to_string(&path)?;
            src.as_str().each(move|item|each(self, item))?;
        } else {
            return Err(format!("{path}: not found").into())
        }) 
    }
}
impl Profile {
    fn load_template (&mut self, dsl: impl Dsl) -> Usually<&mut Self> {
        dsl.src()?.unwrap_or_default().each(|item|Ok(match () {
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
                    Some(tail) => self.view = tail.src()?.unwrap_or_default().into(),
                    _ => return Err(format!("missing view definition").into())
                },
                dsl => return Err(format!("unexpected: {dsl:?}").into())
            },
            _ => return Err(format!("unexpected: {dsl:?}").into())
        }));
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

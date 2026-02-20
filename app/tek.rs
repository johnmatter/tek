#![allow(clippy::unit_arg)]
#![feature(adt_const_params,
           associated_type_defaults,
           closure_lifetime_binder,
           if_let_guard,
           impl_trait_in_assoc_type,
           trait_alias,
           type_alias_impl_trait,
           type_changing_struct_update)]
#[cfg(test)] mod tek_test;
#[allow(unused)] pub(crate) use ::{
    std::path::{Path, PathBuf},
    std::sync::{Arc, RwLock},
    std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    std::error::Error,
    std::collections::BTreeMap,
    std::fmt::Write,
    std::cmp::Ord,
    std::ffi::OsString,
    std::fmt::{Debug, Formatter},
    std::fs::File,
    std::ops::{Add, Sub, Mul, Div, Rem},
    std::thread::JoinHandle,
    xdg::BaseDirectories,
    atomic_float::*,
    tek_device::{*, tek_engine::*},
    tengri::{*, input::*, output::*, tui::*},
    tengri::tui::ratatui::{
        self,
        prelude::{Rect, Style, Stylize, Buffer, Modifier, buffer::Cell, Color::{self, *}},
        widgets::{Widget, canvas::{Canvas, Line}},
    },
    tengri::tui::crossterm::{
        self,
        event::{Event, KeyEvent, KeyCode::{self, *}},
    },
};
pub mod model {
    use super::{*, gui::*};
    /// Total state
    #[derive(Default, Debug)] pub struct App {
        /// Base color.
        pub color:   ItemTheme,
        /// Must not be dropped for the duration of the process
        pub jack:    Jack<'static>,
        /// Display size
        pub size:    Measure<TuiOut>,
        /// Performance counter
        pub perf:    PerfModel,
        /// Available view modes and input bindings
        pub config:  Config,
        /// Currently selected mode
        pub mode:    Arc<Mode<Arc<str>>>,
        /// Undo history
        pub history: Vec<(AppCommand, Option<AppCommand>)>,
        /// Dialog overlay
        pub dialog:  Dialog,
        /// Contains all recently created clips.
        pub pool:    Pool,
        /// Contains the currently edited musical arrangement
        pub project: Arrangement,
        /// Error, if any
        pub error:   Arc<RwLock<Option<Arc<str>>>>
    }
    /// Configuration: mode, view, and bind definitions.
    #[derive(Default, Debug)] pub struct Config {
        /// XDG base directories of running user.
        pub dirs:  BaseDirectories,
        /// Active collection of interaction modes.
        pub modes: Modes,
        /// Active collection of event bindings.
        pub binds: Binds,
        /// Active collection of view definitions.
        pub views: Views,
    }
    /// Collection of interaction modes.
    pub type Modes = Arc<RwLock<BTreeMap<Arc<str>, Arc<Mode<Arc<str>>>>>>;
    /// Collection of input bindings.
    pub type Binds = Arc<RwLock<BTreeMap<Arc<str>, Bind<TuiEvent, Arc<str>>>>>;
    /// Collection of view definitions.
    pub type Views = Arc<RwLock<BTreeMap<Arc<str>, Arc<str>>>>;
    /// Group of view and keys definitions.
    #[derive(Default, Debug)]
    pub struct Mode<D: Language + Ord> {
        pub path:  PathBuf,
        pub name:  Vec<D>,
        pub info:  Vec<D>,
        pub view:  Vec<D>,
        pub keys:  Vec<D>,
        pub modes: Modes,
    }
    /// An nput binding.
    #[derive(Debug)]
    pub struct Bind<E, C>(
        /// Map of each event (e.g. key combination) to
        /// all command expressions bound to it by
        /// all loaded input layers.
        pub BTreeMap<E, Vec<Binding<C>>>
    );
    /// An input binding.
    #[derive(Debug, Clone)]
    pub struct Binding<C> {
        pub commands:    Arc<[C]>,
        pub condition:   Option<Condition>,
        pub description: Option<Arc<str>>,
        pub source:      Option<Arc<PathBuf>>,
    }
    /// Input bindings are only returned if this evaluates to true
    #[derive(Clone)]
    pub struct Condition(
        pub Arc<Box<dyn Fn()->bool + Send + Sync>>
    );
    def_command!(AppCommand: |app: App| {
        Nop => Ok(None),
        Confirm => Ok(match &app.dialog {
            Dialog::Menu(index, items) => {
                let callback = items.0[*index].1.clone();
                callback(app)?;
                None
            },
            _ => todo!(),
        }),
        Cancel => todo!(),                                               // TODO delegate:
        Inc { axis: Axis } => Ok(match (&app.dialog, axis) {
            (Dialog::None, _) => todo!(),
            (Dialog::Menu(_, _), Axis::Y) => AppCommand::SetDialog { dialog: app.dialog.menu_next() }
                .execute(app)?,
            _ => todo!()
        }),
        Dec { axis: Axis } => Ok(match (&app.dialog, axis) {
            (Dialog::None, _) => None,
            (Dialog::Menu(_, _), Axis::Y) => AppCommand::SetDialog { dialog: app.dialog.menu_prev() }
                .execute(app)?,
            _ => todo!()
        }),
        SetDialog { dialog: Dialog } => {
            swap_value(&mut app.dialog, dialog, |dialog|Self::SetDialog { dialog })
        },
    });
}
pub mod core {
    use super::{*, model::*, gui::*};
    impl App {
        /// Create a new application from a project, config, and mode
        pub fn new (
            jack:    &Jack<'static>,
            project: Arrangement,
            config:  Config,
            mode:    impl AsRef<str>
        ) -> Self {
            let color  = ItemTheme::random();
            let dialog = Dialog::welcome();
            let jack   = jack.clone();
            let mode   = config.get_mode(mode).unwrap();
            Self { color, dialog, jack, mode, config, project, ..Default::default() }
        }
    }
    impl Config {
        const CONFIG_DIR: &'static str = "tek";
        const CONFIG_SUB: &'static str = "v0";
        const CONFIG:     &'static str = "tek.edn";
        const DEFAULTS:   &'static str = include_str!("./tek.edn");
        /// Create a new app configuration from a set of XDG base directories,
        pub fn new (dirs: Option<BaseDirectories>) -> Self {
            let default = ||BaseDirectories::with_profile(Self::CONFIG_DIR, Self::CONFIG_SUB);
            let dirs = dirs.unwrap_or_else(default);
            Self { dirs, ..Default::default() }
        }
        /// Write initial contents of configuration.
        pub fn init (&mut self) -> Usually<()> {
            self.init_one(Self::CONFIG, Self::DEFAULTS, |cfgs, dsl|cfgs.add(&dsl))?;
            Ok(())
        }
        /// Write initial contents of a configuration file.
        pub fn init_one (
            &mut self, path: &str, defaults: &str, mut each: impl FnMut(&mut Self, &str)->Usually<()>
        ) -> Usually<()> {
            if self.dirs.find_config_file(path).is_none() {
                //println!("Creating {path:?}");
                std::fs::write(self.dirs.place_config_file(path)?, defaults)?;
            }
            Ok(if let Some(path) = self.dirs.find_config_file(path) {
                //println!("Loading {path:?}");
                let src = std::fs::read_to_string(&path)?;
                src.as_str().each(move|item|each(self, item))?;
            } else {
                return Err(format!("{path}: not found").into())
            })
        }
        /// Add statements to configuration from [Dsl] source.
        pub fn add (&mut self, dsl: impl Language) -> Usually<()> {
            dsl.each(|item|self.add_one(item))
        }
        fn add_one (&self, item: impl Language) -> Usually<()> {
            if let Some(expr) = item.expr()? {
                let head = expr.head()?;
                let tail = expr.tail()?;
                let name = tail.head()?;
                let body = tail.tail()?;
                //println!("Config::load: {} {} {}", head.unwrap_or_default(), name.unwrap_or_default(), body.unwrap_or_default());
                match head {
                    Some("mode") if let Some(name) = name => load_mode(&self.modes, &name, &body)?,
                    Some("keys") if let Some(name) = name => load_bind(&self.binds, &name, &body)?,
                    Some("view") if let Some(name) = name => load_view(&self.views, &name, &body)?,
                    _ => return Err(format!("Config::load: expected view/keys/mode, got: {item:?}").into())
                }
                Ok(())
            } else {
                return Err(format!("Config::load: expected expr, got: {item:?}").into())
            }
        }
        fn get_mode (&self, mode: impl AsRef<str>) -> Option<Arc<Mode<Arc<str>>>> {
            self.modes.clone().read().unwrap().get(mode.as_ref()).cloned()
        }
    }
    pub fn load_view (views: &Views, name: &impl AsRef<str>, body: &impl Language) -> Usually<()> {
        views.write().unwrap().insert(name.as_ref().into(), body.src()?.unwrap_or_default().into());
        Ok(())
    }
    pub fn load_mode (modes: &Modes, name: &impl AsRef<str>, body: &impl Language) -> Usually<()> {
        let mut mode = Mode::default();
        body.each(|item|mode.add(item))?;
        modes.write().unwrap().insert(name.as_ref().into(), Arc::new(mode));
        Ok(())
    }
    pub fn load_bind (binds: &Binds, name: &impl AsRef<str>, body: &impl Language) -> Usually<()> {
        let mut map = Bind::new();
        body.each(|item|if item.expr().head() == Ok(Some("see")) {
            // TODO
            Ok(())
        } else if let Ok(Some(_word)) = item.expr().head().word() {
            if let Some(key) = TuiEvent::from_dsl(item.expr()?.head()?)? {
                map.add(key, Binding {
                    commands:    [item.expr()?.tail()?.unwrap_or_default().into()].into(),
                    condition:   None,
                    description: None,
                    source:      None
                });
                Ok(())
            } else if Some(":char") == item.expr()?.head()? {
                // TODO
                return Ok(())
            } else {
                return Err(format!("Config::load_bind: invalid key: {:?}", item.expr()?.head()?).into())
            }
        } else {
            return Err(format!("Config::load_bind: unexpected: {item:?}").into())
        })?;
        binds.write().unwrap().insert(name.as_ref().into(), map);
        Ok(())
    }
    impl Mode<Arc<str>> {
        fn add (&mut self, dsl: impl Language) -> Usually<()> {
            Ok(if let Ok(Some(expr)) = dsl.expr() && let Ok(Some(head)) = expr.head() {
                //println!("Mode::add: {head} {:?}", expr.tail());
                let tail = expr.tail()?.map(|x|x.trim()).unwrap_or("");
                match head {
                    "name" => self.name.push(tail.into()),
                    "info" => self.info.push(tail.into()),
                    "keys" => tail.each(|expr|{
                        self.keys.push(expr.trim().into());
                        Ok(())
                    })?,
                    "mode" => if let Some(id) = tail.head()? {
                        load_mode(&self.modes, &id, &tail.tail())?;
                    } else {
                        return Err(format!("Mode::add: self: incomplete: {expr:?}").into());
                    },
                    _ => self.view.push(tail.into())
                };
            } else if let Ok(Some(word)) = dsl.word() {
                self.view.push(word.into());
            } else {
                return Err(format!("Mode::add: unexpected: {dsl:?}").into());
            })
        }
    }
    impl<E: Clone + Ord, C> Bind<E, C> {
        /// Create a new event map
        pub fn new () -> Self {
            Default::default()
        }
        /// Add a binding to an owned event map.
        pub fn def (mut self, event: E, binding: Binding<C>) -> Self {
            self.add(event, binding);
            self
        }
        /// Add a binding to an event map.
        pub fn add (&mut self, event: E, binding: Binding<C>) -> &mut Self {
            if !self.0.contains_key(&event) {
                self.0.insert(event.clone(), Default::default());
            }
            self.0.get_mut(&event).unwrap().push(binding);
            self
        }
        /// Return the binding(s) that correspond to an event.
        pub fn query (&self, event: &E) -> Option<&[Binding<C>]> {
            self.0.get(event).map(|x|x.as_slice())
        }
        /// Return the first binding that corresponds to an event, considering conditions.
        pub fn dispatch (&self, event: &E) -> Option<&Binding<C>> {
            self.query(event)
                .map(|bb|bb.iter().filter(|b|b.condition.as_ref().map(|c|(c.0)()).unwrap_or(true)).next())
                .flatten()
        }
    }
    impl<C> Binding<C> {
        pub fn from_dsl (dsl: impl Language) -> Usually<Self> {
            let command:     Option<C>            = None;
            let condition:   Option<Condition>    = None;
            let description: Option<Arc<str>>     = None;
            let source:      Option<Arc<PathBuf>> = None;
            if let Some(command) = command {
                Ok(Self { commands: [command].into(), condition, description, source })
            } else {
                Err(format!("no command in {dsl:?}").into())
            }
        }
    }
}
pub mod tui {
    use super::{*, model::*, gui::*};
    impl Draw<TuiOut> for App {
        fn draw (&self, to: &mut TuiOut) {
            if let Some(e) = self.error.read().unwrap().as_ref() {
                to.place_at(to.area(), e);
            }
            for (_index, dsl) in self.mode.view.iter().enumerate() {
                if let Err(e) = self.view(to, dsl) {
                    *self.error.write().unwrap() = Some(format!("{e}").into());
                    break;
                }
            }
        }
    }
    impl<D: Language + Ord> Draw<TuiOut> for Mode<D> {
        fn draw (&self, _to: &mut TuiOut) {
            //self.content().draw(to)
        }
    }
    impl View<TuiOut, ()> for App {
        fn view_expr <'a> (&'a self, to: &mut TuiOut, expr: &'a impl Expression) -> Usually<()> {
            if evaluate_output_expression(self, to, expr)?
            || evaluate_output_expression_tui(self, to, expr)? {
                Ok(())
            } else {
                Err(format!("App::view_expr: unexpected: {expr:?}").into())
            }
        }
        fn view_word <'a> (&'a self, to: &mut TuiOut, dsl: &'a impl Expression) -> Usually<()> {
            let mut frags = dsl.src()?.unwrap().split("/");
            match frags.next() {
                Some(":logo")   => to.place(&view_logo()),
                Some(":status") => to.place(&Fixed::Y(1, "TODO: Status Bar")),
                Some(":meters") => match frags.next() {
                    Some("input")  => to.place(&Tui::bg(Rgb(30, 30, 30), Fill::Y(Align::s("Input Meters")))),
                    Some("output") => to.place(&Tui::bg(Rgb(30, 30, 30), Fill::Y(Align::s("Output Meters")))),
                    _ => panic!()
                },
                Some(":tracks") => match frags.next() {
                    None            => to.place(&"TODO tracks"),
                    Some("names")   => to.place(&self.project.view_track_names(self.color.clone())),//Tui::bg(Rgb(40, 40, 40), Fill::X(Align::w("Track Names")))),
                    Some("inputs")  => to.place(&Tui::bg(Rgb(40, 40, 40), Fill::X(Align::w("Track Inputs")))),
                    Some("devices") => to.place(&Tui::bg(Rgb(40, 40, 40), Fill::X(Align::w("Track Devices")))),
                    Some("outputs") => to.place(&Tui::bg(Rgb(40, 40, 40), Fill::X(Align::w("Track Outputs")))),
                    _ => panic!()
                },
                Some(":scenes") => match frags.next() {
                    None                  => to.place(&"TODO scenes"),
                    Some(":scenes/names") => to.place(&"TODO Scene Names"),
                    _ => panic!()
                },
                Some(":editor") => to.place(&"TODO Editor"),
                Some(":dialog") => match frags.next() {
                    Some("menu") => to.place(&if let Dialog::Menu(selected, items) = &self.dialog {
                        let items = items.clone();
                        let selected = selected;
                        Some(Fill::XY(Thunk::new(move|to: &mut TuiOut|{
                            for (index, MenuItem(item, _)) in items.0.iter().enumerate() {
                                to.place(&Push::Y((2 * index) as u16,
                                    Tui::fg_bg(
                                        if *selected == index { Rgb(240,200,180) } else { Rgb(200, 200, 200) },
                                        if *selected == index { Rgb(80, 80, 50)  } else { Rgb(30,  30,  30)  },
                                        Fixed::Y(2, Align::n(Fill::X(item)))
                                    )));
                            }
                        })))
                    } else {
                        None
                    }),
                    _ => unimplemented!("App::view_word: {dsl:?} ({frags:?})"),
                },
                Some(":templates") => to.place(&{
                    let modes  = self.config.modes.clone();
                    let height = (modes.read().unwrap().len() * 2) as u16;
                    Fixed::Y(height, Min::X(30, Thunk::new(move |to: &mut TuiOut|{
                        for (index, (id, profile)) in modes.read().unwrap().iter().enumerate() {
                            let bg         = if index == 0 { Rgb(70,70,70) } else { Rgb(50,50,50) };
                            let name       = profile.name.get(0).map(|x|x.as_ref()).unwrap_or("<no name>");
                            let info       = profile.info.get(0).map(|x|x.as_ref()).unwrap_or("<no info>");
                            let fg1        = Rgb(224, 192, 128);
                            let fg2        = Rgb(224, 128,  32);
                            let field_name = Fill::X(Align::w(Tui::fg(fg1, name)));
                            let field_id   = Fill::X(Align::e(Tui::fg(fg2, id)));
                            let field_info = Fill::X(Align::w(info));
                            to.place(&Push::Y((2 * index) as u16,
                                Fixed::Y(2, Fill::X(Tui::bg(bg, Bsp::s(
                                    Bsp::a(field_name, field_id), field_info))))));
                        }
                    })))
                }),
                Some(":sessions") => to.place(&Fixed::Y(6, Min::X(30, Thunk::new(|to: &mut TuiOut|{
                    let fg = Rgb(224, 192, 128);
                    for (index, name) in ["session1", "session2", "session3"].iter().enumerate() {
                        let bg = if index == 0 { Rgb(50,50,50) } else { Rgb(40,40,40) };
                        to.place(&Push::Y((2 * index) as u16,
                            &Fixed::Y(2, Fill::X(Tui::bg(bg, Align::w(Tui::fg(fg, name)))))));
                    }
                })))),
                Some(":browse/title") => to.place(&Fill::X(Align::w(FieldV(ItemColor::default(),
                    match self.dialog.browser_target().unwrap() {
                       BrowseTarget::SaveProject     => "Save project:",
                       BrowseTarget::LoadProject     => "Load project:",
                       BrowseTarget::ImportSample(_) => "Import sample:",
                       BrowseTarget::ExportSample(_) => "Export sample:",
                       BrowseTarget::ImportClip(_)   => "Import clip:",
                       BrowseTarget::ExportClip(_)   => "Export clip:",
                    }, Shrink::X(3, Fixed::Y(1, Tui::fg(Tui::g(96), Repeat::X("🭻")))))))),
                Some(":device") => {
                    let selected = self.dialog.device_kind().unwrap();
                    to.place(&Bsp::s(Tui::bold(true, "Add device"), Map::south(1,
                        move||device_kinds().iter(),
                        move|_label: &&'static str, i|{
                            let bg = if i == selected { Rgb(64,128,32) } else { Rgb(0,0,0) };
                            let lb = if i == selected { "[ " } else { "  " };
                            let rb = if i == selected { " ]" } else { "  " };
                            Fill::X(Tui::bg(bg, Bsp::e(lb, Bsp::w(rb, "FIXME device name")))) })))
                },
                Some(":debug") => to.place(&Fixed::Y(1, format!("[{:?}]", to.area()))),
                Some(_) => {
                    let views = self.config.views.read().unwrap();
                    if let Some(dsl) = views.get(dsl.src()?.unwrap()) {
                        let dsl = dsl.clone();
                        std::mem::drop(views);
                        self.view(to, &dsl)?
                    } else {
                        unimplemented!("{dsl:?}");
                    }
                },
                _ => unreachable!()
            }
            Ok(())
        }
    }
    fn view_logo () -> impl Content<TuiOut> {
        Fixed::XY(32, 7, Tui::bold(true, Tui::fg(Rgb(240,200,180), col!{
            Fixed::Y(1, ""),
            Fixed::Y(1, ""),
            Fixed::Y(1, "~~ ╓─╥─╖ ╓──╖ ╥  ╖ ~~~~~~~~~~~~"),
            Fixed::Y(1, Bsp::e("~~~~ ║ ~ ╟─╌ ~╟─<  ~~ ", Bsp::e(Tui::fg(Rgb(230,100,40), "v0.3.0"), " ~~"))),
            Fixed::Y(1, "~~~~ ╨ ~ ╙──╜ ╨  ╜ ~~~~~~~~~~~~"),
        })))
    }
    handle!(TuiIn: |self: App, input|{
        let commands = collect_commands(self, input)?;
        let history  = execute_commands(self, commands)?;
        self.history.extend(history.into_iter());
        Ok(None)
    });
    fn collect_commands (
        app: &App, input: &TuiIn
    ) -> Usually<Vec<AppCommand>> {
        let mut commands = vec![];
        for id in app.mode.keys.iter() {
            if let Some(event_map) = app.config.binds.clone().read().unwrap().get(id.as_ref())
            && let Some(bindings)  = event_map.query(input.event()) {
                for binding in bindings {
                    for command in binding.commands.iter() {
                        if let Some(command) = app.resolve(command)? as Option<AppCommand> {
                            commands.push(command)
                        }
                    }
                }
            }
        }
        Ok(commands)
    }
    fn execute_commands (
        app: &mut App, commands: Vec<AppCommand>
    ) -> Usually<Vec<(AppCommand, Option<AppCommand>)>> {
        let mut history = vec![];
        for command in commands.into_iter() {
            let result = command.execute(app);
            match result { Err(err) => { history.push((command, None)); return Err(err)  }
                           Ok(undo) => { history.push((command, undo)); } };
        }
        Ok(history)
    }
}
pub mod ns {
    use super::{*, model::*, gui::*};
    macro_rules!primitive(($T:ty: $name:ident)=>{
        fn $name (src: impl Language) -> Perhaps<$T> {
            Ok(if let Some(src) = src.src()? { Some(to_number(src)? as $T) } else { None }) } });
    primitive!(u8:    try_to_u8);
    primitive!(u16:   try_to_u16);
    primitive!(usize: try_to_usize);
    primitive!(isize: try_to_isize);
    namespace!(App: Arc<str> { literal = |dsl|Ok(dsl.src()?.map(|x|x.into())); });
    namespace!(App: u8       { literal = |dsl|try_to_u8(dsl); });
    namespace!(App: u16      { literal = |dsl|try_to_u16(dsl); symbol = |app| {
        ":w/sidebar"        => app.project.w_sidebar(app.editor().is_some()),
        ":h/sample-detail"  => 6.max(app.measure_height() as u16 * 3 / 9), }; });
    namespace!(App: isize    { literal = |dsl|try_to_isize(dsl); });
    namespace!(App: usize    { literal = |dsl|try_to_usize(dsl); symbol = |app| {
        ":scene-count"      => app.scenes().len(),
        ":track-count"      => app.tracks().len(),
        ":device-kind"      => app.dialog.device_kind().unwrap_or(0),
        ":device-kind/next" => app.dialog.device_kind_next().unwrap_or(0),
        ":device-kind/prev" => app.dialog.device_kind_prev().unwrap_or(0), }; });
    // Provide boolean values.
    namespace!(App: bool { symbol = |app| {
        ":mode/editor"         => app.project.editor.is_some(),
        ":focused/dialog"      => !matches!(app.dialog, Dialog::None),
        ":focused/message"     => matches!(app.dialog, Dialog::Message(..)),
        ":focused/add_device"  => matches!(app.dialog, Dialog::Device(..)),
        ":focused/browser"     => app.dialog.browser().is_some(),
        ":focused/pool/import" => matches!(app.pool.mode, Some(PoolMode::Import(..))),
        ":focused/pool/export" => matches!(app.pool.mode, Some(PoolMode::Export(..))),
        ":focused/pool/rename" => matches!(app.pool.mode, Some(PoolMode::Rename(..))),
        ":focused/pool/length" => matches!(app.pool.mode, Some(PoolMode::Length(..))),
        ":focused/clip"        => !app.editor_focused() && matches!(app.selection(), Selection::TrackClip{..}),
        ":focused/track"       => !app.editor_focused() && matches!(app.selection(), Selection::Track(..)),
        ":focused/scene"       => !app.editor_focused() && matches!(app.selection(), Selection::Scene(..)),
        ":focused/mix"         => !app.editor_focused() && matches!(app.selection(), Selection::Mix),
    }; });
    // TODO: provide colors here
    namespace!(App: ItemTheme {});
    namespace!(App: Dialog { symbol = |app| {
        ":dialog/none"          => Dialog::None,
        ":dialog/options"       => Dialog::Options,
        ":dialog/device"        => Dialog::Device(0),
        ":dialog/device/prev"   => Dialog::Device(0),
        ":dialog/device/next"   => Dialog::Device(0),
        ":dialog/help"          => Dialog::Help(0),
        ":dialog/save"          => Dialog::Browse(BrowseTarget::SaveProject,
            Browse::new(None).unwrap().into()),
        ":dialog/load"          => Dialog::Browse(BrowseTarget::LoadProject,
            Browse::new(None).unwrap().into()),
        ":dialog/import/clip"   => Dialog::Browse(BrowseTarget::ImportClip(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/export/clip"   => Dialog::Browse(BrowseTarget::ExportClip(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/import/sample" => Dialog::Browse(BrowseTarget::ImportSample(Default::default()),
            Browse::new(None).unwrap().into()),
        ":dialog/export/sample" => Dialog::Browse(BrowseTarget::ExportSample(Default::default()),
            Browse::new(None).unwrap().into()),
    }; });
    namespace!(App: Selection { symbol = |app| {
        ":select/scene"      => app.selection().select_scene(app.tracks().len()),
        ":select/scene/next" => app.selection().select_scene_next(app.scenes().len()),
        ":select/scene/prev" => app.selection().select_scene_prev(),
        ":select/track"      => app.selection().select_track(app.tracks().len()),
        ":select/track/next" => app.selection().select_track_next(app.tracks().len()),
        ":select/track/prev" => app.selection().select_track_prev(),
    }; });
    namespace!(App: Color {
        symbol     = |app| {
            ":color/bg" => Color::Rgb(28, 32, 36),
        };
        expression = |app| {
            "g"   (n: u8) => Color::Rgb(n, n, n),
            "rgb" (r: u8, g: u8, b: u8) => Color::Rgb(r, g, b),
        };
    });
    namespace!(App: Option<u7> { symbol = |app| {
        ":editor/pitch" => Some((app.editor().as_ref().map(|e|e.get_note_pos()).unwrap() as u8).into())
    }; });
    namespace!(App: Option<usize> { symbol = |app| {
        ":selected/scene" => app.selection().scene(),
        ":selected/track" => app.selection().track(),
    }; });
    namespace!(App: Option<Arc<RwLock<MidiClip>>> {
        symbol = |app| { ":selected/clip" => if let Selection::TrackClip { track, scene } = app.selection() { app.scenes()[*scene].clips[*track].clone() } else { None } };
    });
    impl<'a> Namespace<'a, AppCommand> for App { symbols!('a |app| -> AppCommand {
        "x/inc"   => AppCommand::Inc { axis: Axis::X },
        "x/dec"   => AppCommand::Dec { axis: Axis::X },
        "y/inc"   => AppCommand::Inc { axis: Axis::Y },
        "y/dec"   => AppCommand::Dec { axis: Axis::Y },
        "confirm" => AppCommand::Confirm,
        "cancel"  => AppCommand::Cancel, }); }
}
pub mod gui {
    use super::{*, model::*};
    #[derive(Debug, Copy, Clone)]
    pub enum Axis { X, Y, Z, I }
    /// Various possible dialog modes.
    #[derive(Debug, Clone, Default, PartialEq)] pub enum Dialog {
        #[default] None,
        Help(usize),
        Menu(usize, MenuItems),
        Device(usize),
        Message(Arc<str>),
        Browse(BrowseTarget, Arc<Browse>),
        Options,
    }
    #[derive(Debug, Clone, Default, PartialEq)] pub struct MenuItems(
        pub Arc<[MenuItem]>
    );
    #[derive(Clone)] pub struct MenuItem(
        /// Label
        pub Arc<str>,
        /// Callback
        pub Arc<Box<dyn Fn(&mut App)->Usually<()> + Send + Sync>>
    );
    impl App {
        pub fn update_clock (&self) {
            ViewCache::update_clock(&self.project.clock.view_cache, self.clock(), self.size.w() > 80)
        }
        /// Set modal dialog.
        pub fn set_dialog (&mut self, mut dialog: Dialog) -> Dialog {
            std::mem::swap(&mut self.dialog, &mut dialog);
            dialog
        }
        /// Set picked device in device pick dialog.
        pub fn device_pick (&mut self, index: usize) {
            self.dialog = Dialog::Device(index);
        }
        pub fn add_device (&mut self, index: usize) -> Usually<()> {
            match index {
                0 => {
                    let name    = self.jack.with_client(|c|c.name().to_string());
                    let midi    = self.project.track().expect("no active track").sequencer.midi_outs[0].port_name();
                    let track   = self.track().expect("no active track");
                    let port    = format!("{}/Sampler", &track.name);
                    let connect = Connect::exact(format!("{name}:{midi}"));
                    let sampler = if let Ok(sampler) = Sampler::new(
                        &self.jack, &port, &[connect], &[&[], &[]], &[&[], &[]]
                    ) {
                        self.dialog = Dialog::None;
                        Device::Sampler(sampler)
                    } else {
                        self.dialog = Dialog::Message("Failed to add device.".into());
                        return Err("failed to add device".into())
                    };
                    let track   = self.track_mut().expect("no active track");
                    track.devices.push(sampler);
                    Ok(())
                },
                1 => {
                    todo!();
                    Ok(())
                },
                _ => unreachable!(),
            }
        }
        /// Return reference to content browser if open.
        pub fn browser (&self) -> Option<&Browse> {
            if let Dialog::Browse(_, ref b) = self.dialog { Some(b) } else { None }
        }
        /// Is a MIDI editor currently focused?
        pub fn editor_focused (&self) -> bool { false }
        /// Toggle MIDI editor.
        pub fn toggle_editor (&mut self, value: Option<bool>) {
            //FIXME: self.editing.store(value.unwrap_or_else(||!self.is_editing()), Relaxed);
            let value = value.unwrap_or_else(||!self.editor().is_some());
            if value {
                // Create new clip in pool when entering empty cell
                if let Selection::TrackClip { track, scene } = *self.selection()
                && let Some(scene) = self.project.scenes.get_mut(scene)
                && let Some(slot)  = scene.clips.get_mut(track)
                && slot.is_none()
                && let Some(track) = self.project.tracks.get_mut(track)
                {
                    let (index, mut clip) = self.pool.add_new_clip();
                    // autocolor: new clip colors from scene and track color
                    let color = track.color.base.mix(scene.color.base, 0.5);
                    clip.write().unwrap().color = ItemColor::random_near(color, 0.2).into();
                    if let Some(editor) = &mut self.project.editor {
                        editor.set_clip(Some(&clip));
                    }
                    *slot = Some(clip.clone());
                    //Some(clip)
                } else {
                    //None
                }
            } else if let Selection::TrackClip { track, scene } = *self.selection()
                && let Some(scene) = self.project.scenes.get_mut(scene)
                && let Some(slot) = scene.clips.get_mut(track)
                && let Some(clip) = slot.as_mut()
            {
                // Remove clip from arrangement when exiting empty clip editor
                let mut swapped = None;
                if clip.read().unwrap().count_midi_messages() == 0 {
                    std::mem::swap(&mut swapped, slot);
                }
                if let Some(clip) = swapped {
                    self.pool.delete_clip(&clip.read().unwrap());
                }
            }
        }
    }
    impl Dialog {
        pub fn welcome () -> Self {
            Self::Menu(1, MenuItems([
                MenuItem("Resume session".into(),     Arc::new(Box::new(|_|Ok(())))),
                MenuItem("Create new session".into(), Arc::new(Box::new(|app|Ok({
                    app.dialog = Dialog::None;
                    app.mode = app.config.modes.clone().read().unwrap().get(":arranger").cloned().unwrap();
                })))),
                MenuItem("Load old session".into(),   Arc::new(Box::new(|_|Ok(())))),
            ].into()))
        }
        pub fn menu_next (&self) -> Self {
            match self {
                Self::Menu(index, items) => Self::Menu(wrap_inc(*index, items.0.len()), items.clone()),
                _ => Self::None
            }
        }
        pub fn menu_prev (&self) -> Self {
            match self {
                Self::Menu(index, items) => Self::Menu(wrap_dec(*index, items.0.len()), items.clone()),
                _ => Self::None
            }
        }
        pub fn menu_selected (&self) -> Option<usize> { if let Self::Menu(selected, _) = self { Some(*selected) } else { None } }
        pub fn device_kind (&self) -> Option<usize> { if let Self::Device(index) = self { Some(*index) } else { None } }
        pub fn device_kind_next (&self) -> Option<usize> { self.device_kind().map(|index|(index + 1) % device_kinds().len()) }
        pub fn device_kind_prev (&self) -> Option<usize> { self.device_kind().map(|index|index.overflowing_sub(1).0.min(device_kinds().len().saturating_sub(1))) }
        pub fn message (&self) -> Option<&str> { todo!() }
        pub fn browser (&self) -> Option<&Arc<Browse>> { todo!() }
        pub fn browser_target (&self) -> Option<&BrowseTarget> { todo!() }
    }
}
pub mod audio {
    use super::{*, model::*};
    audio!(
        |self: App, client, scope|{
            let t0 = self.perf.get_t0();
            self.clock().update_from_scope(scope).unwrap();
            let midi_in = self.project.midi_input_collect(scope);
            if let Some(editor) = &self.editor() {
                let mut pitch: Option<u7> = None;
                for port in midi_in.iter() {
                    for event in port.iter() {
                        if let (_, Ok(LiveEvent::Midi {message: MidiMessage::NoteOn {key, ..}, ..}))
                            = event
                        {
                            pitch = Some(key.clone());
                        }
                    }
                }
                if let Some(pitch) = pitch {
                    editor.set_note_pos(pitch.as_int() as usize);
                }
            }
            let result = self.project.process_tracks(client, scope);
            self.perf.update_from_jack_scope(t0, scope);
            result
        };
        |self, event|{
            use JackEvent::*;
            match event {
                SampleRate(sr) => { self.clock().timebase.sr.set(sr as f64); },
                PortRegistration(_id, true) => {
                    //let port = self.jack().port_by_id(id);
                    //println!("\rport add: {id} {port:?}");
                    //println!("\rport add: {id}");
                },
                PortRegistration(_id, false) => {
                    /*println!("\rport del: {id}")*/
                },
                PortsConnected(_a, _b, true) => { /*println!("\rport conn: {a} {b}")*/ },
                PortsConnected(_a, _b, false) => { /*println!("\rport disc: {a} {b}")*/ },
                ClientRegistration(_id, true) => {},
                ClientRegistration(_id, false) => {},
                ThreadInit => {},
                XRun => {},
                GraphReorder => {},
                _ => { panic!("{event:?}"); }
            }
        }
    );
}
pub mod glue {
    use super::{*, model::*, gui::*};
    has!(Jack<'static>:      |self: App|self.jack);
    has!(Pool:               |self: App|self.pool);
    has!(Dialog:             |self: App|self.dialog);
    has!(Clock:              |self: App|self.project.clock);
    has!(Option<MidiEditor>: |self: App|self.project.editor);
    has!(Selection:          |self: App|self.project.selection);
    has!(Vec<MidiInput>:     |self: App|self.project.midi_ins);
    has!(Vec<MidiOutput>:    |self: App|self.project.midi_outs);
    has!(Vec<Scene>:         |self: App|self.project.scenes);
    has!(Vec<Track>:         |self: App|self.project.tracks);
    has!(Measure<TuiOut>:    |self: App|self.size);
    has_clips!(              |self: App|self.pool.clips);
    maybe_has!(Track: |self: App| { MaybeHas::<Track>::get(&self.project) };
                                  { MaybeHas::<Track>::get_mut(&mut self.project) });
    maybe_has!(Scene: |self: App| { MaybeHas::<Scene>::get(&self.project) };
                                  { MaybeHas::<Scene>::get_mut(&mut self.project) });
    impl HasJack<'static> for App { fn jack (&self) -> &Jack<'static> { &self.jack } }
    impl HasClipsSize     for App { fn clips_size (&self) -> &Measure<TuiOut> { &self.project.size_inner } }
    impl HasTrackScroll   for App { fn track_scroll (&self) -> usize { self.project.track_scroll() } }
    impl HasSceneScroll   for App { fn scene_scroll (&self) -> usize { self.project.scene_scroll() } }
    impl Default for AppCommand { fn default () -> Self { Self::Nop } }
    impl ScenesView for App {
        fn w_side       (&self) -> u16 { 20 }
        fn w_mid        (&self) -> u16 { (self.measure_width() as u16).saturating_sub(self.w_side()) }
        fn h_scenes     (&self) -> u16 { (self.measure_height() as u16).saturating_sub(20) }
    }
    impl Default for MenuItem { fn default () -> Self { Self("".into(), Arc::new(Box::new(|_|Ok(())))) } }
    impl PartialEq for MenuItem { fn eq (&self, other: &Self) -> bool { self.0 == other.0 } }
    impl AsRef<Arc<[MenuItem]>> for MenuItems { fn as_ref (&self) -> &Arc<[MenuItem]> { &self.0 } }
    impl_debug!(MenuItem |self, w| { write!(w, "{}", &self.0) });
    impl_debug!(Condition |self, w| { write!(w, "*") });
    /// Default is always empty map regardless if `E` and `C` implement [Default].
    impl<E, C> Default for Bind<E, C> { fn default () -> Self { Self(Default::default()) } }
}
/// Command-line configuration.
#[cfg(feature = "cli")] pub mod cli {
    use super::{*, model::*};
    use clap::{self, Parser, Subcommand};
    /// CLI banner.
    const HEADER: &'static str = r#"

~ █▀█▀█ █▀▀█ █  █  ~~~  ~  ~ ~~  ~  ~  ~ ~~ ~ ~  ~  ~
    █   █▀   █▀▀▄  ~ v0.4.0, 2026 winter (or is it) ~
 ~  ▀   █▀▀█ ▀  ▀ ~  ~~~  ~ ~  ~   ~ ~~~ ~~~ ~   ~~ "#;
    #[derive(Debug, Parser)]
    #[command(name = "tek", version, about = Some(HEADER), long_about = Some(HEADER))]
    pub struct Cli {
        /// Pre-defined configuration modes.
        ///
        /// TODO: Replace these with scripted configurations.
        #[command(subcommand)] action: Action,
    }
    /// Application modes
    #[derive(Debug, Clone, Subcommand, Default)]
    enum Action {
        /// Continue where you left off
        #[default] Resume,
        /// Run headlessly in current session.
        Headless,
        /// Show status of current session.
        Status,
        /// List known sessions.
        List,
        /// Continue work in a copy of the current session.
        Fork,
        /// Create a new empty session.
        New {
            /// Name of JACK client
            #[arg(short='n', long)] name: Option<String>,
            /// Whether to attempt to become transport master
            #[arg(short='Y', long, default_value_t = false)] sync_lead: bool,
           /// Whether to sync to external transport master
            #[arg(short='y', long, default_value_t = true)] sync_follow: bool,
            /// Initial tempo in beats per minute
            #[arg(short='b', long, default_value = None)] bpm: Option<f64>,
            /// Whether to include a transport toolbar (default: true)
            #[arg(short='c', long, default_value_t = true)] show_clock: bool,
            /// MIDI outs to connect to (multiple instances accepted)
            #[arg(short='I', long)] midi_from: Vec<String>,
            /// MIDI outs to connect to (multiple instances accepted)
            #[arg(short='i', long)] midi_from_re: Vec<String>,
            /// MIDI ins to connect to (multiple instances accepted)
            #[arg(short='O', long)] midi_to: Vec<String>,
            /// MIDI ins to connect to (multiple instances accepted)
            #[arg(short='o', long)] midi_to_re: Vec<String>,
            /// Audio outs to connect to left input
            #[arg(short='l', long)] left_from: Vec<String>,
            /// Audio outs to connect to right input
            #[arg(short='r', long)] right_from: Vec<String>,
            /// Audio ins to connect from left output
            #[arg(short='L', long)] left_to: Vec<String>,
            /// Audio ins to connect from right output
            #[arg(short='R', long)] right_to: Vec<String>,
            /// Tracks to create
            #[arg(short='t', long)] tracks: Option<usize>,
            /// Scenes to create
            #[arg(short='s', long)] scenes: Option<usize>,
        },
        /// Import media as new session.
        Import,
        /// Show configuration.
        Config,
        /// Show version.
        Version,
    }
    impl Cli {
        pub fn run (&self) -> Usually<()> {
            if let Action::Version = self.action {
                return Ok(self.show_version())
            }
            let mut config = Config::new(None);
            config.init()?;
            if let Action::Config = self.action {
                self.show_config(&config);
            } else if let Action::List = self.action {
                todo!("list sessions")
            } else if let Action::Resume = self.action {
                todo!("resume session")
            } else if let Action::New {
                name, bpm, tracks, scenes, sync_lead, sync_follow,
                midi_from, midi_from_re, midi_to, midi_to_re,
                left_from, right_from, left_to, right_to, ..
            } = &self.action {

                // Connect to JACK
                let name = name.as_ref().map_or("tek", |x|x.as_str());
                let jack = Jack::new(&name)?;

                // Collect MIDI IO:
                let midi_ins  = Connect::collect(&midi_from, &[] as &[&str], &midi_from_re).iter().enumerate()
                    .map(|(index, connect)|jack.midi_in(&format!("M/{index}"), &[connect.clone()]))
                    .collect::<Result<Vec<_>, _>>()?;
                let midi_outs = Connect::collect(&midi_to, &[] as &[&str], &midi_to_re).iter().enumerate()
                    .map(|(index, connect)|jack.midi_out(&format!("{index}/M"), &[connect.clone()]))
                    .collect::<Result<Vec<_>, _>>()?;

                // TODO: Collect audio IO:
                let empty        = &[] as &[&str];
                let left_froms   = Connect::collect(&left_from,  empty, empty);
                let left_tos     = Connect::collect(&left_to,    empty, empty);
                let right_froms  = Connect::collect(&right_from, empty, empty);
                let right_tos    = Connect::collect(&right_to,   empty, empty);
                let _audio_froms = &[left_froms.as_slice(), right_froms.as_slice()];
                let _audio_tos   = &[left_tos.as_slice(),   right_tos.as_slice()];

                // Create initial project:
                let clock = Clock::new(&jack, *bpm)?;
                let mut project = Arrangement::new(&jack, None, clock, vec![], vec![],
                    midi_ins, midi_outs);
                project.tracks_add(tracks.unwrap_or(0), None, &[], &[])?;
                project.scenes_add(scenes.unwrap_or(0))?;

                if matches!(self.action, Action::Status) {

                    // Show status and exit
                    self.show_status(&project);

                } else {

                    // Initialize the app state
                    let app = App::new(&jack, project, config, ":menu");

                    if matches!(self.action, Action::Headless) {

                        // TODO: Headless mode (daemon + client over IPC, then over network...)
                        println!("todo headless");

                    } else {

                        // Run the [Tui] and [Jack] threads with the [App] state.
                        Tui::run(true, jack.run(move|jack|{
                            jack.sync_lead(*sync_lead, |mut state|{
                                let clock = app.clock();
                                clock.playhead.update_from_sample(state.position.frame() as f64);
                                state.position.bbt = Some(clock.bbt());
                                state.position
                            })?;
                            jack.sync_follow(*sync_follow)?;
                            Ok(app)
                        })?)?;

                    }

                }
            }
            Ok(())
        }
        fn show_version (&self) {
            println!("todo version");
        }
        fn show_config (&self, config: &Config) {
            use ::ansi_term::Color::*;
            println!("{:?}", config.dirs);
            for (k, v) in config.views.read().unwrap().iter() {
                println!("{} {} {v}", Green.paint("VIEW"), Green.bold().paint(format!("{k:<16}")));
            }
            for (k, v) in config.binds.read().unwrap().iter() {
                println!("{} {}", Green.paint("BIND"), Green.bold().paint(format!("{k:<16}")));
                for (k, v) in v.0.iter() {
                    print!("{} ", &Yellow.paint(match &k.0 {
                        Event::Key(KeyEvent { modifiers, .. }) =>
                            format!("{:>16}", format!("{modifiers}")),
                        _ => unimplemented!()
                    }));
                    print!("{}", &Yellow.bold().paint(match &k.0 {
                        Event::Key(KeyEvent { code, .. }) =>
                            format!("{:<10}", format!("{code}")),
                        _ => unimplemented!()
                    }));
                    for v in v.iter() {
                        print!(" => {:?}", v.commands);
                        print!(" {}", v.condition.as_ref().map(|x|format!("{x:?}")).unwrap_or_default());
                        println!(" {}", v.description.as_ref().map(|x|x.as_ref()).unwrap_or_default());
                        //println!(" {:?}", v.source);
                    }
                }
            }
            for (k, v) in config.modes.read().unwrap().iter() {
                println!();
                for v in v.name.iter() { print!("{}", Green.bold().paint(format!("{v} "))); }
                for v in v.info.iter() { print!("\n{}", Green.paint(format!("{v}"))); }
                print!("\n{} {}", Blue.paint("TOOL"), Green.bold().paint(format!("{k:<16}")));
                print!("\n{}", Blue.paint("KEYS"));
                for v in v.keys.iter() { print!("{}", Green.paint(format!(" {v}"))); }
                println!();
                for (k, v) in v.modes.read().unwrap().iter() {
                    print!("{} {} {:?}",
                        Blue.paint("MODE"),
                        Green.bold().paint(format!("{k:<16}")),
                        v.name);
                    print!(" INFO={:?}",
                        v.info);
                    print!(" VIEW={:?}",
                        v.view);
                    println!(" KEYS={:?}",
                        v.keys);
                }
                print!("{}", Blue.paint("VIEW"));
                for v in v.view.iter() { print!("{}", Green.paint(format!(" {v}"))); }
                println!();
            }
        }
        fn show_status (&self, project: &Arrangement) {
            println!("Name:        {:?}",   &project.name);
            println!("JACK:        {:?}",   &project.jack);
            println!("Buffer:      {:?}",   &project.clock.chunk);
            println!("Sample rate: {:?}",   &project.clock.timebase.sr);
            println!("MIDI PPQ:    {:?}",   &project.clock.timebase.ppq);
            println!("Tempo:       {:?}",   &project.clock.timebase.bpm);
            println!("Quantize:    {:?}",   &project.clock.quant);
            println!("Launch:      {:?}",   &project.clock.sync);
            println!("Playhead:    {:?}us", &project.clock.playhead.usec);
            println!("Playhead:    {:?}s",  &project.clock.playhead.sample);
            println!("Playhead:    {:?}p",  &project.clock.playhead.pulse);
            println!("Started:     {:?}",   &project.clock.started);
            println!("Tracks:");
            for (i, t) in project.tracks.iter().enumerate() {
                println!("  Track {i}:   {} {} {:?} {:?}", t.name, t.width,
                    &t.sequencer.play_clip, &t.sequencer.next_clip);
            }
            println!("Scenes:");
            for (i, t) in project.scenes.iter().enumerate() {
                println!("  Scene {i}:   {} {:?}", &t.name, &t.clips);
            }
            println!("MIDI Ins:    {:?}",   &project.midi_ins);
            println!("MIDI Outs:   {:?}",   &project.midi_outs);
            println!("Audio Ins:   {:?}",   &project.audio_ins);
            println!("Audio Outs:  {:?}",   &project.audio_outs);
            // TODO git integration
            // TODO dawvert integration
        }
    }
}
/// Command-line entrypoint.
#[cfg(feature = "cli")] pub fn main () -> Usually<()> {
    use clap::Parser;
    crate::cli::Cli::parse().run()
}

///////////////////////////////////////////////////////////////////////////////////////////////////

//pub fn view_nil (_: &App) -> TuiCb {
    //|to|to.place(&Fill::XY("·"))
//}

                //Bsp::s("",
                    //Map::south(1,
                        //move||app.config.binds.layers.iter()
                            //.filter_map(|a|(a.0)(app).then_some(a.1))
                            //.flat_map(|a|a)
                            //.filter_map(|x|if let Value::Exp(_, iter)=x.value{ Some(iter) } else { None })
                            //.skip(offset)
                            //.take(20),
                        //|mut b,i|Fixed::X(60, Align::w(Bsp::e("(", Bsp::e(
                            //b.next().map(|t|Fixed::X(16, Align::w(Tui::fg(Rgb(64,224,0), format!("{}", t.value))))),
                            //Bsp::e(" ", Align::w(format!("{}", b.0.0.trim()))))))))))),

            //Dialog::Browse(BrowseTarget::Load, browser) => {
                //"bobcat".boxed()
                    ////Bsp::s(
                        ////Fill::X(Align::w(Margin::XY(1, 1, Bsp::e(
                            ////Tui::bold(true, " Load project: "),
                            ////Shrink::X(3, Fixed::Y(1, RepeatH("🭻"))))))),
                        ////Outer(true, Style::default().fg(Tui::g(96)))
                            ////.enclose(Fill::XY(browser)))
            //},
            //Dialog::Browse(BrowseTarget::Export, browser) => {
                //"bobcat".boxed()
                    ////Bsp::s(
                        ////Fill::X(Align::w(Margin::XY(1, 1, Bsp::e(
                            ////Tui::bold(true, " Export: "),
                            ////Shrink::X(3, Fixed::Y(1, RepeatH("🭻"))))))),
                        ////Outer(true, Style::default().fg(Tui::g(96)))
                            ////.enclose(Fill::XY(browser)))
            //},
            //Dialog::Browse(BrowseTarget::Import, browser) => {
                //"bobcat".boxed()
                    ////Bsp::s(
                        ////Fill::X(Align::w(Margin::XY(1, 1, Bsp::e(
                            ////Tui::bold(true, " Import: "),
                            ////Shrink::X(3, Fixed::Y(1, RepeatH("🭻"))))))),
                        ////Outer(true, Style::default().fg(Tui::g(96)))
                            ////.enclose(Fill::XY(browser)))
            //},
//
    //pub fn view_history (&self) -> impl Content<TuiOut> {
        //Fixed::Y(1, Fill::X(Align::w(FieldH(self.color,
            //format!("History ({})", self.history.len()),
                //self.history.last().map(|last|Fill::X(Align::w(format!("{:?}", last.0))))))))
    //}
    //pub fn view_status_h2 (&self) -> impl Content<TuiOut> {
        //self.update_clock();
        //let theme     = self.color;
        //let clock     = self.clock();
        //let playing   = clock.is_rolling();
        //let cache     = clock.view_cache.clone();
        ////let selection = self.selection().describe(self.tracks(), self.scenes());
        //let hist_len  = self.history.len();
        //let hist_last = self.history.last();
        //Fixed::Y(2, Stack::east(move|add: &mut dyn FnMut(&dyn Draw<TuiOut>)|{
            //add(&Fixed::X(5, Tui::bg(if playing { Rgb(0, 128, 0) } else { Rgb(128, 64, 0) },
                //Either::new(false, // TODO
                    //Thunk::new(move||Fixed::X(9, Either::new(playing,
                        //Tui::fg(Rgb(0, 255, 0),   " PLAYING "),
                        //Tui::fg(Rgb(255, 128, 0), " STOPPED ")))
                    //),
                    //Thunk::new(move||Fixed::X(5, Either::new(playing,
                        //Tui::fg(Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
                        //Tui::fg(Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",))))
                    //)
                //)
            //)));
            //add(&" ");
            //{
                //let cache = cache.read().unwrap();
                //add(&Fixed::X(15, Align::w(Bsp::s(
                    //FieldH(theme, "Beat", cache.beat.view.clone()),
                    //FieldH(theme, "Time", cache.time.view.clone()),
                //))));
                //add(&Fixed::X(13, Align::w(Bsp::s(
                    //Fill::X(Align::w(FieldH(theme, "BPM", cache.bpm.view.clone()))),
                    //Fill::X(Align::w(FieldH(theme, "SR ", cache.sr.view.clone()))),
                //))));
                //add(&Fixed::X(12, Align::w(Bsp::s(
                    //Fill::X(Align::w(FieldH(theme, "Buf", cache.buf.view.clone()))),
                    //Fill::X(Align::w(FieldH(theme, "Lat", cache.lat.view.clone()))),
                //))));
                ////add(&Bsp::s(
                    //////Fill::X(Align::w(FieldH(theme, "Selected", Align::w(selection)))),
                    ////Fill::X(Align::w(FieldH(theme, format!("History ({})", hist_len),
                        ////hist_last.map(|last|Fill::X(Align::w(format!("{:?}", last.0))))))),
                    ////""
                ////));
                //////if let Some(last) = self.history.last() {
                    //////add(&FieldV(theme, format!("History ({})", self.history.len()),
                        //////Fill::X(Align::w(format!("{:?}", last.0)))));
                //////}
            //}
        //}))
    //}
    //pub fn view_status_v (&self) -> impl Content<TuiOut> + use<'_> {
        //self.update_clock();
        //let cache   = self.project.clock.view_cache.read().unwrap();
        //let theme   = self.color;
        //let playing = self.clock().is_rolling();
        //Tui::bg(theme.darker.rgb, Fixed::XY(20, 5, Outer(true, Style::default().fg(Tui::g(96))).enclose(
            //col!(
                //Fill::X(Align::w(Bsp::e(
                    //Align::w(Tui::bg(if playing { Rgb(0, 128, 0) } else { Rgb(128, 64, 0) },
                        //Either::new(false, // TODO
                            //Thunk::new(move||Fixed::X(9, Either::new(playing,
                                //Tui::fg(Rgb(0, 255, 0),   " PLAYING "),
                                //Tui::fg(Rgb(255, 128, 0), " STOPPED ")))
                            //),
                            //Thunk::new(move||Fixed::X(5, Either::new(playing,
                                //Tui::fg(Rgb(0, 255, 0),   Bsp::s(" 🭍🭑🬽 ", " 🭞🭜🭘 ",)),
                                //Tui::fg(Rgb(255, 128, 0), Bsp::s(" ▗▄▖ ", " ▝▀▘ ",))))
                            //)
                        //)
                    //)),
                    //Bsp::s(
                        //FieldH(theme, "Beat", cache.beat.view.clone()),
                        //FieldH(theme, "Time", cache.time.view.clone()),
                    //),
                //))),
                //Fill::X(Align::w(FieldH(theme, "BPM", cache.bpm.view.clone()))),
                //Fill::X(Align::w(FieldH(theme, "SR ", cache.sr.view.clone()))),
                //Fill::X(Align::w(FieldH(theme, "Buf", Bsp::e(cache.buf.view.clone(), Bsp::e(" = ", cache.lat.view.clone()))))),
            //))))
    //}
    //pub fn view_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.update_clock();
        //let cache = self.project.clock.view_cache.read().unwrap();
        //view_status(Some(self.project.selection.describe(self.tracks(), self.scenes())),
            //cache.sr.view.clone(), cache.buf.view.clone(), cache.lat.view.clone())
    //}
    //pub fn view_transport (&self) -> impl Content<TuiOut> + use<'_> {
        //self.update_clock();
        //let cache = self.project.clock.view_cache.read().unwrap();
        //view_transport(self.project.clock.is_rolling(),
            //cache.bpm.view.clone(), cache.beat.view.clone(), cache.time.view.clone())
    //}
    //pub fn view_editor (&self) -> impl Content<TuiOut> + use<'_> {
        //let bg = self.editor()
            //.and_then(|editor|editor.clip().clone())
            //.map(|clip|clip.read().unwrap().color.darker)
            //.unwrap_or(self.color.darker);
        //Fill::XY(Tui::bg(bg.rgb, self.editor()))
    //}
    //pub fn view_editor_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.editor().map(|e|Fixed::X(20, Outer(true, Style::default().fg(Tui::g(96))).enclose(
            //Fill::Y(Align::n(Bsp::s(e.clip_status(), e.edit_status()))))))
    //}
    //pub fn view_midi_ins_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_midi_ins_status(self.color)
    //}
    //pub fn view_midi_outs_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_midi_outs_status(self.color)
    //}
    //pub fn view_audio_ins_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_audio_ins_status(self.color)
    //}
    //pub fn view_audio_outs_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_audio_outs_status(self.color)
    //}
    //pub fn view_scenes (&self) -> impl Content<TuiOut> + use<'_> {
        //Bsp::e(
            //Fixed::X(20, Align::nw(self.project.view_scenes_names())),
            //self.project.view_scenes_clips(),
        //)
    //}
    //pub fn view_scenes_names (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_scenes_names()
    //}
    //pub fn view_scenes_clips (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.view_scenes_clips()
    //}
    //pub fn view_tracks_inputs <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        //Fixed::Y(1 + self.project.midi_ins.len() as u16,
            //self.project.view_inputs(self.color))
    //}
    //pub fn view_tracks_outputs <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        //self.project.view_outputs(self.color)
    //}
    //pub fn view_tracks_devices <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        //Fixed::Y(4, self.project.view_track_devices(self.color))
    //}
    //pub fn view_tracks_names <'a> (&'a self) -> impl Content<TuiOut> + use<'a> {
        //Fixed::Y(2, self.project.view_track_names(self.color))
    //}
    //pub fn view_pool (&self) -> impl Content<TuiOut> + use<'_> {
        //Fixed::X(20, Bsp::s(
            //Fill::X(Align::w(FieldH(self.color, "Clip pool:", ""))),
            //Fill::Y(Align::n(Tui::bg(Rgb(0, 0, 0), Outer(true, Style::default().fg(Tui::g(96)))
                //.enclose(PoolView(&self.pool)))))))
    //}
    //pub fn view_samples_keys (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.sampler().map(|s|s.view_list(true, self.editor().unwrap()))
    //}
    //pub fn view_samples_grid (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.sampler().map(|s|s.view_grid())
    //}
    //pub fn view_sample_viewer (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.sampler().map(|s|s.view_sample(self.editor().unwrap().get_note_pos()))
    //}
    //pub fn view_sample_info (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.sampler().map(|s|s.view_sample_info(self.editor().unwrap().get_note_pos()))
    //}
    //pub fn view_sample_status (&self) -> impl Content<TuiOut> + use<'_> {
        //self.project.sampler().map(|s|Outer(true, Style::default().fg(Tui::g(96))).enclose(
            //Fill::Y(Align::n(s.view_sample_status(self.editor().unwrap().get_note_pos())))))
    //}
            ////let options = ||["Projects", "Settings", "Help", "Quit"].iter();
            ////let option  = |a,i|Tui::fg(Rgb(255,255,255), format!("{}", a));
            ////Bsp::s(Tui::bold(true, "tek!"), Bsp::s("", Map::south(1, options, option)))

    //AppCommand => {
        //("x/inc" /
        //("stop-all") => todo!(),//app.project.stop_all(),
        //("enqueue", clip: Option<Arc<RwLock<MidiClip>>>) => todo!(),
        //("history", delta: isize) => todo!(),
        //("zoom", zoom: usize) => todo!(),
        //("select", selection: Selection) => todo!(),
        //("dialog"  / command: DialogCommand) => todo!(),
        //("project" / command: ArrangementCommand) => todo!(),
        //("clock" / command: ClockCommand) => todo!(),
        //("sampler" / command: SamplerCommand) => todo!(),
        //("pool" / command: PoolCommand) => todo!(),
        //("edit" / editor:  MidiEditCommand) => todo!(),
    //};

    //DialogCommand;

    //ArrangementCommand;

    //ClockCommand;

    //SamplerCommand;

    //PoolCommand;

    //MidiEditCommand;


//take!(DialogCommand      |state: App, iter|Take::take(&state.dialog, iter));
//#[derive(Clone, Debug)]
//pub enum DialogCommand {
    //Open { dialog: Dialog },
    //Close
//}

//impl Command<Option<Dialog>> for DialogCommand {
    //fn execute (self, state: &mut Option<Dialog>) -> Perhaps<Self> {
        //match self {
            //Self::Open { dialog } => {
                //*state = Some(dialog);
            //},
            //Self::Close => {
                //*state = None;
            //}
        //};
        //Ok(None)
    //}
//}

//dsl!(DialogCommand: |self: Dialog, iter|todo!());
//Dsl::take(&mut self.dialog, iter));

//#[tengri_proc::command(Option<Dialog>)]//Nope.
//impl DialogCommand {
    //fn open (dialog: &mut Option<Dialog>, new: Dialog) -> Perhaps<Self> {
        //*dialog = Some(new);
        //Ok(None)
    //}
    //fn close (dialog: &mut Option<Dialog>) -> Perhaps<Self> {
        //*dialog = None;
        //Ok(None)
    //}
//}
//
//dsl_bind!(AppCommand: App {
    //enqueue  = |app, clip:  Option<Arc<RwLock<MidiClip>>>| { todo!() };
    //history  = |app, delta: isize| { todo!() };
    //zoom     = |app, zoom:  usize| { todo!() };
    //stop_all = |app| { app.tracks_stop_all(); Ok(None) };
    ////dialog   = |app, command: DialogCommand|
        ////Ok(command.delegate(&mut app.dialog, |c|Self::Dialog{command: c})?);
    //project  = |app, command: ArrangementCommand|
        //Ok(command.delegate(&mut app.project, |c|Self::Project{command: c})?);
    //clock    = |app, command: ClockCommand|
        //Ok(command.execute(app.clock_mut())?.map(|c|Self::Clock{command: c}));
    //sampler  = |app, command: SamplerCommand|
        //Ok(app.project.sampler_mut().map(|s|command.delegate(s, |command|Self::Sampler{command}))
            //.transpose()?.flatten());
    //pool     = |app, command: PoolCommand| {
        //let undo = command.clone().delegate(&mut app.pool, |command|AppCommand::Pool{command})?;
        //// update linked editor after pool action
        //match command {
            //// autoselect: automatically load selected clip in editor
            //PoolCommand::Select { .. } |
            //// autocolor: update color in all places simultaneously
            //PoolCommand::Clip { command: PoolClipCommand::SetColor { .. } } => {
                //let clip = app.pool.clip().clone();
                //app.editor_mut().map(|editor|editor.set_clip(clip.as_ref()))
            //},
            //_ => None
        //};
        //Ok(undo)
    //};
    //select   = |app, selection: Selection| {
        //*app.project.selection_mut() = selection;
        ////todo!
        ////if let Some(ref mut editor) = app.editor_mut() {
            ////editor.set_clip(match selection {
                ////Selection::TrackClip { track, scene } if let Some(Some(Some(clip))) = app
                    ////.project
                    ////.scenes.get(scene)
                    ////.map(|s|s.clips.get(track))
                ////=>
                    ////Some(clip),
                ////_ =>
                    ////None
            ////});
        ////}
        //Ok(None)
        ////("select"  [t: usize, s: usize] Some(match (t.expect("no track"), s.expect("no scene")) {
            ////(0, 0) => Self::Select(Selection::Mix),
            ////(t, 0) => Self::Select(Selection::Track(t)),
            ////(0, s) => Self::Select(Selection::Scene(s)),
            ////(t, s) => Self::Select(Selection::TrackClip { track: t, scene: s }) })))
        //// autoedit: load focused clip in editor.
    //};
    ////fn color (app: &mut App, theme: ItemTheme) -> Perhaps<Self> {
        ////Ok(app.set_color(Some(theme)).map(|theme|Self::Color{theme}))
    ////}
    ////fn launch (app: &mut App) -> Perhaps<Self> {
        ////app.project.launch();
        ////Ok(None)
    ////}
    //toggle_editor = |app, value: bool|{ app.toggle_editor(Some(value)); Ok(None) };
    //editor = |app, command: MidiEditCommand| Ok(if let Some(editor) = app.editor_mut() {
        //let undo = command.clone().delegate(editor, |command|AppCommand::Editor{command})?;
        //// update linked sampler after editor action
        //app.project.sampler_mut().map(|sampler|match command {
            //// autoselect: automatically select sample in sampler
            //MidiEditCommand::SetNotePos { pos } => { sampler.set_note_pos(pos); },
            //_ => {}
        //});
        //undo
    //} else {
        //None
    //});
//});
//take!(ClockCommand       |state: App, iter|Take::take(state.clock(), iter));
//take!(MidiEditCommand    |state: App, iter|Ok(state.editor().map(|x|Take::take(x, iter)).transpose()?.flatten()));
//take!(PoolCommand        |state: App, iter|Take::take(&state.pool, iter));
//take!(SamplerCommand     |state: App, iter|Ok(state.project.sampler().map(|x|Take::take(x, iter)).transpose()?.flatten()));
//take!(ArrangementCommand |state: App, iter|Take::take(&state.project, iter));



///////////////////////////////////////////////////////////////////////////////////////////////////
//has_editor!(|self: App|{
    //editor = self.editor;
    //editor_w = {
        //let size      = self.size.w();
        //let editor    = self.editor.as_ref().expect("missing editor");
        //let time_len  = editor.time_len().get();
        //let time_zoom = editor.time_zoom().get().max(1);
        //(5 + (time_len / time_zoom)).min(size.saturating_sub(20)).max(16)
    //};
    //editor_h = 15;
    //is_editing = self.editor.is_some();
//});



use crate::*;
pub(crate) use ratatui::buffer::Cell;
pub(crate) use crossterm::{ExecutableCommand};
pub use crossterm::event::{Event, KeyEvent, KeyCode, KeyModifiers};
pub use ratatui::prelude::{Rect, Style, Color, Buffer};
pub use ratatui::style::{Stylize, Modifier};
use ratatui::backend::{Backend, CrosstermBackend};
use std::io::Stdout;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen,
    enable_raw_mode, disable_raw_mode
};

pub struct Tui {
    exited:  Arc<AtomicBool>,
    buffer:  usize,
    buffers: [Buffer;2],
    backend: CrosstermBackend<Stdout>,
    event:   RwLock<Option<TuiEvent>>,
    area:    [u16;4],
}

impl Engine for Tui {
    type Unit        = u16;
    type Area        = [Self::Unit;4];
    type HandleInput = Self;
    type Handled     = bool;
    fn exited (&self) -> bool {
        self.exited.fetch_and(true, Ordering::Relaxed)
    }
    fn setup (&mut self) -> Usually<()> {
        let better_panic_handler = Settings::auto().verbosity(Verbosity::Full).create_panic_handler();
        std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo|{
            stdout().execute(LeaveAlternateScreen).unwrap();
            CrosstermBackend::new(stdout()).show_cursor().unwrap();
            disable_raw_mode().unwrap();
            better_panic_handler(info);
        }));
        stdout().execute(EnterAlternateScreen)?;
        self.backend.hide_cursor()?;
        enable_raw_mode().map_err(Into::into)
    }
    fn teardown (&mut self) -> Usually<()> {
        stdout().execute(LeaveAlternateScreen)?;
        self.backend.show_cursor()?;
        disable_raw_mode().map_err(Into::into)
    }
    // FIXME
    fn area (&self) -> Self::Area {
        self.area
    }
    #[inline]
    fn with_area (&mut self, x: u16, y: u16, w: u16, h: u16) -> &mut Self {
        self.with_rect([x, y, w, h]);
        self
    }
    #[inline]
    fn render_in (
        &mut self, area: [u16;4], widget: &impl Widget<Engine = Self>
    ) -> Perhaps<[u16;4]> {
        let last = self.area;
        self.area = area;
        let next = widget.render(self)?;
        self.area = last;
        Ok(next)
    }
}
impl Tui {
    /// Run the main loop.
    pub fn run <R: Component<Tui> + Sized + 'static> (
        state: Arc<RwLock<R>>
    ) -> Usually<Arc<RwLock<R>>> {
        let backend = CrosstermBackend::new(stdout());
        let area    = backend.size()?;
        let mut engine = Self {
            exited:  Arc::new(AtomicBool::new(false)),
            event:   RwLock::new(None),
            buffer:  0,
            buffers: [Buffer::empty(area), Buffer::empty(area)],
            backend,
            area: area.xywh(),
        };
        engine.setup()?;
        let engine = Arc::new(RwLock::new(engine));
        let _input_thread = {
            let engine = engine.clone();
            let state  = state.clone();
            let poll   = Duration::from_millis(100);
            spawn(move || loop {
                if ::crossterm::event::poll(poll).is_ok() {
                    let event = TuiEvent::Input(::crossterm::event::read().unwrap());
                    match event {
                        key!(Ctrl-KeyCode::Char('c')) => {
                            engine.write().unwrap().exited.store(true, Ordering::Relaxed);
                        },
                        _ => {
                            *engine.write().unwrap().event.write().unwrap() = Some(event);
                            if let Err(e) = state.write().unwrap().handle(&*engine.read().unwrap()) {
                                panic!("{e}")
                            }
                        }
                    }
                }
                if engine.read().unwrap().exited() {
                    break
                }
                //engine.read().unwrap().handle(&mut *state.write().unwrap()).expect("handle failed");
            })
        };
        let main_thread = {
            let engine = engine.clone();
            let state  = state.clone();
            let sleep  = Duration::from_millis(20);
            spawn(move || loop {
                let size = {
                    let engine = engine.read().unwrap();
                    if engine.exited() {
                        break
                    }
                    engine.backend.size().expect("get size failed").xywh()
                };
                {
                    let mut engine = engine.write().unwrap();
                    engine.area = size;
                    state.read().unwrap().render(&mut engine).expect("render failed");
                    engine.flip();
                    std::mem::drop(engine);
                }
                std::thread::sleep(sleep);
            })
        };
        main_thread.join().expect("main thread failed");
        engine.write().unwrap().teardown()?;
        Ok(state)
    }
    pub fn event (&self) -> TuiEvent {
        self.event.read().unwrap().clone().unwrap()
    }
    pub fn buffer (&mut self) -> &mut Buffer {
        &mut self.buffers[self.buffer]
    }
    fn flip (&mut self) {
        let previous_buffer = &self.buffers[1 - self.buffer];
        let current_buffer  = &self.buffers[self.buffer];
        let updates = previous_buffer.diff(current_buffer);
        self.backend.draw(updates.into_iter()).expect("failed to render");
        self.buffers[1 - self.buffer].reset();
        self.buffer = 1 - self.buffer;
    }
    pub fn buffer_update (&mut self, area: [u16;4], callback: &impl Fn(&mut Cell, u16, u16)) {
        buffer_update(self.buffer(), area, callback)
    }
    pub fn fill_bg (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_bg(color);})
    }
    pub fn fill_fg (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_fg(color);})
    }
    pub fn fill_ul (&mut self, area: [u16;4], color: Color) {
        self.buffer_update(area, &|cell,_,_|{
            cell.modifier = ratatui::prelude::Modifier::UNDERLINED;
            cell.underline_color = color;
        })
    }
    pub fn fill_char (&mut self, area: [u16;4], c: char) {
        self.buffer_update(area, &|cell,_,_|{cell.set_char(c);})
    }
    pub fn make_dim (&mut self) {
        for cell in self.buffer().content.iter_mut() {
            cell.bg = ratatui::style::Color::Rgb(30,30,30);
            cell.fg = ratatui::style::Color::Rgb(100,100,100);
            cell.modifier = ratatui::style::Modifier::DIM;
        }
    }
    pub fn blit (
        &mut self, text: &impl AsRef<str>, x: u16, y: u16, style: Option<Style>
    ) -> Perhaps<[u16;4]> {
        let text = text.as_ref();
        let buf = self.buffer();
        if x < buf.area.width && y < buf.area.height {
            buf.set_string(x, y, text, style.unwrap_or(Style::default()));
        }
        Ok(Some([x, y, text.len() as u16, 1]))
    }
    #[inline]
    pub fn alter_area (
        &mut self, alter: impl Fn([u16;4])->[u16;4]
    ) -> &mut Self {
        let [x, y, w, h] = alter(self.area.xywh());
        self.with_area(x, y, w, h)
    }
    #[inline]
    pub fn with_rect (&mut self, area: [u16;4]) -> &mut Self {
        self.area = area;
        self
    }
}
#[derive(Debug, Clone)]
pub enum TuiEvent {
    /// Terminal input
    Input(::crossterm::event::Event),
    /// Update values but not the whole form.
    Update,
    /// Update the whole form.
    Redraw,
    /// Device gains focus
    Focus,
    /// Device loses focus
    Blur,
    // /// JACK notification
    // Jack(JackEvent)
}

impl Area<u16> for Rect {
    fn x (&self) -> u16 { self.x }
    fn y (&self) -> u16 { self.y }
    fn w (&self) -> u16 { self.width }
    fn h (&self) -> u16 { self.height }
}

pub fn half_block (lower: bool, upper: bool) -> Option<char> {
    match (lower, upper) {
        (true, true)  => Some('█'),
        (true, false) => Some('▄'),
        (false, true) => Some('▀'),
        _ => None
    }
}

#[derive(Default)]
pub struct BigBuffer {
    pub width:   usize,
    pub height:  usize,
    pub content: Vec<Cell>
}

impl BigBuffer {
    pub fn new (width: usize, height: usize) -> Self {
        Self { width, height, content: vec![Cell::default(); width*height] }
    }
    pub fn get (&self, x: usize, y: usize) -> Option<&Cell> {
        let i = self.index_of(x, y);
        self.content.get(i)
    }
    pub fn get_mut (&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let i = self.index_of(x, y);
        self.content.get_mut(i)
    }
    pub fn index_of (&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
}

pub fn buffer_update (buf: &mut Buffer, area: [u16;4], callback: &impl Fn(&mut Cell, u16, u16)) {
    for row in 0..area.h() {
        let y = area.y() + row;
        for col in 0..area.w() {
            let x = area.x() + col;
            if x < buf.area.width && y < buf.area.height {
                callback(buf.get_mut(x, y), col, row);
            }
        }
    }
}

impl Widget for &str {
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        let [x, y, ..] = area;
        // TODO: line breaks
        Ok(Some([x, y, self.len() as u16, 1]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = self.layout(to.area())?.unwrap();
        to.blit(&self, area.x(), area.y(), None)?;
        Ok(Some(area))
    }
}

pub struct Styled<T: Widget<Engine = Tui>>(pub Option<Style>, pub T);

impl Widget for Styled<&str> {
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        Ok(Some([area.x(), area.y(), self.1.len() as u16, 1]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = self.layout(to.area())?.unwrap();
        Ok(Some([area.x(), area.y(), self.1.len() as u16, 1]))
    }
}

pub struct Background(pub Color);

impl Widget for Background {
    type Engine = Tui;
    fn layout (&self, [x,y,_,_]: [u16;4]) -> Perhaps<[u16;4]> {
        Ok(Some([x,y,0,0]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        to.fill_bg(to.area(), self.0);
        Ok(Some(to.area))
    }
}

pub const COLOR_BG0: Color = Color::Rgb(30, 33, 36);
pub const COLOR_BG1: Color = Color::Rgb(41, 46, 57);
pub const COLOR_BG2: Color = Color::Rgb(46, 52, 64);
pub const COLOR_BG3: Color = Color::Rgb(59, 66, 82);
pub const COLOR_BG4: Color = Color::Rgb(67, 76, 94);
pub const COLOR_BG5: Color = Color::Rgb(76, 86, 106);

pub trait Theme {
    const BG0:    Color;
    const BG1:    Color;
    const BG2:    Color;
    const BG3:    Color;
    const BG4:    Color;
    const RED:    Color;
    const YELLOW: Color;
    const GREEN:  Color;

    const PLAYING: Color;
    const SEPARATOR: Color;

    fn bg_hier (focused: bool, entered: bool) -> Color {
        if focused && entered {
            Self::BG3
        } else if focused {
            Self::BG2
        } else {
            Self::BG1
        }
    }

    fn bg_hi (focused: bool, entered: bool) -> Color {
        if focused && entered {
            Self::BG2
        } else if focused {
            Self::BG1
        } else {
            Self::BG0
        }
    }

    fn bg_lo (focused: bool, entered: bool) -> Color {
        if focused && entered {
            Self::BG1
        } else if focused {
            Self::BG0
        } else {
            Color::Reset
        }
    }

    fn style_hi (focused: bool, highlight: bool) -> Style {
        if highlight && focused {
            Style::default().yellow().not_dim()
        }  else if highlight {
            Style::default().yellow().dim()
        } else {
            Style::default()
        }
    }
}

pub struct Nord;

impl Theme for Nord {
    const BG0:    Color = Color::Rgb(41, 46, 57);
    const BG1:    Color = Color::Rgb(46, 52, 64);
    const BG2:    Color = Color::Rgb(59, 66, 82);
    const BG3:    Color = Color::Rgb(67, 76, 94);
    const BG4:    Color = Color::Rgb(76, 86, 106);
    const RED:    Color = Color::Rgb(191, 97, 106);
    const YELLOW: Color = Color::Rgb(235, 203, 139);
    const GREEN:  Color = Color::Rgb(163, 190, 140);

    const PLAYING:   Color = Color::Rgb(60, 100, 50);
    const SEPARATOR: Color = Color::Rgb(0, 0, 0);
}

pub const GRAY: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::empty(),
    sub_modifier:    Modifier::empty(),
};

pub const GRAY_NOT_DIM: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::empty(),
    sub_modifier:    Modifier::DIM,
};

pub const DIM: Style = Style {
    fg: None,
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::DIM,
    sub_modifier:    Modifier::empty(),
};

pub const GRAY_DIM: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::DIM,
    sub_modifier:    Modifier::empty(),
};

pub const WHITE_NOT_DIM_BOLD: Style = Style {
    fg: Some(Color::White),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::BOLD,
    sub_modifier:    Modifier::DIM,
};

pub const GRAY_NOT_DIM_BOLD: Style = Style {
    fg: Some(Color::Gray),
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::BOLD,
    sub_modifier:    Modifier::DIM,
};

pub const NOT_DIM: Style = Style {
    fg: None,
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::empty(),
    sub_modifier:    Modifier::DIM,
};

pub const NOT_DIM_GREEN: Style = Style {
    fg: Some(Color::Rgb(96, 255, 32)),
    bg: Some(COLOR_BG1),
    underline_color: None,
    add_modifier:    Modifier::empty(),
    sub_modifier:    Modifier::DIM,
};

pub const NOT_DIM_BOLD: Style = Style {
    fg: None,
    bg: None,
    underline_color: None,
    add_modifier:    Modifier::BOLD,
    sub_modifier:    Modifier::DIM,
};

impl<T: Widget<Engine = Tui>> Widget for Fixed<u16, T> {
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        Ok(match self {
            Self::X(w, _) => (to.w() < *w).then(||[to.x() + *w, to.y(), to.w() - *w, to.h()]),
            Self::Y(h, _) => (to.h() < *h).then(||[to.x(), to.y() + *h, to.w(), to.h() - *h]),
            Self::XY(w, h, _) => (to.w() < *w || to.h() < *h).then(||[
                to.x() + *w, to.y() + *h, to.w() - *w, to.h() - *h
            ])
        }.map(|offset_area|self.inner().layout(offset_area.into())).transpose()?.flatten())
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        // 🡘  🡙 ←🡙→
        if let Some(area) = self.layout(to.area())? {
            to.render_in(area, self.inner())
        } else {
            Ok(None)
        }
    }
}

impl<F> Widget for Split<Tui, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = Tui>)->Usually<()>)->Usually<()>
{
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        let mut w = 0;
        let mut h = 0;
        match self.1 {
            Direction::Down => {
                (self.0)(&mut |component| {
                    if h >= to.h() {
                        return Ok(())
                    }
                    let area = Plus::Y(h, component as &dyn Widget<Engine = Tui>).layout(to)?;
                    if let Some([_, _, width, height]) = area {
                        h += height;
                        w = w.max(width)
                    }
                    Ok(())
                })?;
            },
            Direction::Right => {
                (self.0)(&mut |component| {
                    if w >= to.w() {
                        return Ok(())
                    }
                    let area = Plus::X(w, component as &dyn Widget<Engine = Tui>).layout(to)?;
                    if let Some([_, _, width, height]) = area {
                        w += width;
                        h = h.max(height)
                    }
                    Ok(())
                })?;
            },
            _ => todo!()
        };
        Ok(Some([to.x(), to.y(), w, h]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        let mut w = 0;
        let mut h = 0;
        match self.1 {
            Direction::Down => {
                (self.0)(&mut |component| {
                    if h >= area.h() {
                        return Ok(())
                    }
                    let area = Plus::Y(h, component as &dyn Widget<Engine = Tui>).render(to)?;
                    if let Some([_, _, width, height]) = area {
                        h += height;
                        w = w.max(width)
                    };
                    Ok(())
                })?;
            },
            Direction::Right => {
                (self.0)(&mut |component| {
                    if w >= area.w() {
                        return Ok(())
                    }
                    let area = Plus::X(w, component as &dyn Widget<Engine = Tui>).render(to)?;
                    if let Some([_, _, width, height]) = area {
                        w += width;
                        h = h.max(height)
                    };
                    Ok(())
                })?;
            },
            _ => todo!()
        };
        Ok(Some([area.x(), area.y(), w, h]))
    }
}

impl<F> Widget for Layers<Tui, F>
where
    F: Send + Sync + Fn(&mut dyn FnMut(&dyn Widget<Engine = Tui>)->Usually<()>)->Usually<()>
{
    type Engine = Tui;
    fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
        let [x, y, ..] = area;
        let mut w = 0;
        let mut h = 0;
        (self.0)(&mut |layer| {
            if let Some(layer_area) = layer.layout(area)? {
                w = w.max(layer_area.w());
                h = h.max(layer_area.h());
            }
            Ok(())
        })?;
        Ok(Some([x, y, w, h]))
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        self.layout(to.area())?
            .map(|area|(self.0)(&mut |layer|to.render_in(area, &layer).map(|_|())).map(|_|area))
            .transpose()
    }
}

impl<T: Widget<Engine = Tui>> Content for Inset<u16, T> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        match self {
            Self::X(x, inner) =>
                Plus::X(*x, Shrink::X(*x + *x, Align::X(inner as &dyn Widget<Engine = Tui>))),
            Self::Y(y, inner) =>
                Plus::Y(*y, Shrink::X(*y + *y, Align::Y(inner as &dyn Widget<Engine = Tui>))),
            Self::XY(x, y, inner) =>
                Plus::XY(*x, *y, Shrink::XY(*x, *y, Align::Center(inner as &dyn Widget<Engine = Tui>))),
        }
    }
}

//impl<T: Widget<Engine = Tui>> Widget for Inset<u16, T> {
    //type Engine = Tui;
    //fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        //match self {
            //Self::X(x, inner) => Shrink::X(*x + *x, Align::Center(inner as &dyn Widget<Engine = Tui>)),
            //Self::Y(y, inner) => Shrink::X(*y + *y, Align::Center(inner as &dyn Widget<Engine = Tui>)),
            //Self::XY(x, y, inner) => Shrink::XY(*x, *y, Align::Center(inner as &dyn Widget<Engine = Tui>)),
        //}.layout(to)
    //}
    //fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        //Ok(self.layout(to.area())?.map(|a|to.render_in(a, self.inner())).transpose()?.flatten())
    //}
//}

impl<T: Widget<Engine = Tui>> Widget for Outset<u16, T> {
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        match *self {
            Self::X(x, ref inner)     => Grow::X(x + x, inner as &dyn Widget<Engine = Tui>),
            Self::Y(y, ref inner)     => Grow::Y(y + y, inner as &dyn Widget<Engine = Tui>),
            Self::XY(x, y, ref inner) => Grow::XY(x + x, y + y, inner as &dyn Widget<Engine = Tui>),
        }.layout(to)
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        match *self {
            Self::X(x, ref inner)     => Plus::X(x, inner as &dyn Widget<Engine = Tui>),
            Self::Y(y, ref inner)     => Plus::Y(y, inner as &dyn Widget<Engine = Tui>),
            Self::XY(x, y, ref inner) => Plus::XY(x, y, inner as &dyn Widget<Engine = Tui>),
        }.render(to)
    }
}

pub struct Border<S: BorderStyle>(pub S);

impl<S: BorderStyle> Widget for Border<S> {
    type Engine = Tui;
    fn layout (&self, to: [u16;4]) -> Perhaps<[u16;4]> {
        Outset::XY(1, 1, "").layout(to)
    }
    fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        let area = to.area();
        if area.w() > 2 && area.y() > 2 {
            to.blit(&self.0.nw(), area.x(), area.y(), self.0.style())?;
            to.blit(&self.0.ne(), area.x() + area.w() - 1, area.y(), self.0.style())?;
            to.blit(&self.0.sw(), area.x(), area.y() + area.h() - 1, self.0.style())?;
            to.blit(&self.0.se(), area.x() + area.w() - 1, area.y() + area.h() - 1, self.0.style())?;
            for x in area.x()+1..area.x()+area.w()-1 {
                to.blit(&self.0.n(), x, area.y(), self.0.style())?;
                to.blit(&self.0.s(), x, area.y() + area.h() - 1, self.0.style())?;
            }
            for y in area.y()+1..area.y()+area.h()-1 {
                to.blit(&self.0.w(), area.x(), y, self.0.style())?;
                to.blit(&self.0.e(), area.x() + area.w() - 1, y, self.0.style())?;
            }
        }
        Ok(Some(area))
    }
}

pub trait BorderStyle: Send + Sync {
    const NW: &'static str = "";
    const N:  &'static str = "";
    const NE: &'static str = "";
    const E:  &'static str = "";
    const SE: &'static str = "";
    const S:  &'static str = "";
    const SW: &'static str = "";
    const W:  &'static str = "";

    fn n (&self) -> &str {
        Self::N
    }
    fn s (&self) -> &str {
        Self::S
    }
    fn e (&self) -> &str {
        Self::E
    }
    fn w (&self) -> &str {
        Self::W
    }
    fn nw (&self) -> &str {
        Self::NW
    }
    fn ne (&self) -> &str {
        Self::NE
    }
    fn sw (&self) -> &str {
        Self::SW
    }
    fn se (&self) -> &str {
        Self::SE
    }

    #[inline]
    fn draw <'a> (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
        self.draw_horizontal(to, None)?;
        self.draw_vertical(to, None)?;
        self.draw_corners(to, None)?;
        Ok(Some(to.area))
    }

    #[inline]
    fn draw_horizontal (&self, to: &mut Tui, style: Option<Style>) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_horizontal());
        let [x, x2, y, y2] = area.lrtb();
        for x in x..x2.saturating_sub(1) {
            self.draw_north(to, x, y, style)?;
            self.draw_south(to, x, y2.saturating_sub(1), style)?;
        }
        Ok(area)
    }
    #[inline]
    fn draw_north (&self, to: &mut Tui, x: u16, y: u16, style: Option<Style>) -> Perhaps<[u16;4]> {
        to.blit(&Self::N, x, y, style)
    }
    #[inline]
    fn draw_south (&self, to: &mut Tui, x: u16, y: u16, style: Option<Style>) -> Perhaps<[u16;4]> {
        to.blit(&Self::S, x, y, style)
    }

    #[inline]
    fn draw_vertical (&self, to: &mut Tui, style: Option<Style>) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_vertical());
        let [x, x2, y, y2] = area.lrtb();
        for y in y..y2.saturating_sub(1) {
            to.blit(&Self::W, x, y, style)?;
            to.blit(&Self::E, x2.saturating_sub(1), y, style)?;
        }
        Ok(area)
    }

    #[inline]
    fn draw_corners (&self, to: &mut Tui, style: Option<Style>) -> Usually<[u16;4]> {
        let area = to.area();
        let style = style.or_else(||self.style_corners());
        let [x, y, width, height] = area.xywh();
        if width > 0 && height > 0 {
            to.blit(&Self::NW, x, y, style)?;
            to.blit(&Self::NE, x + width - 1, y, style)?;
            to.blit(&Self::SW, x, y + height - 1, style)?;
            to.blit(&Self::SE, x + width - 1, y + height - 1, style)?;
        }
        Ok(area)
    }

    #[inline]
    fn style (&self) -> Option<Style> {
        None
    }
    #[inline]
    fn style_horizontal (&self) -> Option<Style> {
        self.style()
    }
    #[inline]
    fn style_vertical (&self) -> Option<Style> {
        self.style()
    }
    #[inline]
    fn style_corners (&self) -> Option<Style> {
        self.style()
    }
}

macro_rules! border {
    ($($T:ty {
        $nw:literal $n:literal $ne:literal $w:literal $e:literal $sw:literal $s:literal $se:literal
        $($x:tt)*
    }),+) => {$(
        impl BorderStyle for $T {
            const NW: &'static str = $nw;
            const N:  &'static str = $n;
            const NE: &'static str = $ne;
            const W:  &'static str = $w;
            const E:  &'static str = $e;
            const SW: &'static str = $sw;
            const S:  &'static str = $s;
            const SE: &'static str = $se;
            $($x)*
        }
        impl Widget for $T {
            type Engine = Tui;
            fn layout (&self, area: [u16;4]) -> Perhaps<[u16;4]> {
                Ok(Some(area))
            }
            fn render (&self, to: &mut Tui) -> Perhaps<[u16;4]> {
                self.draw(to)
            }
        }
    )+}
}

pub struct Square(pub Style);
pub struct SquareBold(pub Style);
pub struct Tab(pub Style);
pub struct Lozenge(pub Style);
pub struct Brace(pub Style);
pub struct LozengeDotted(pub Style);
pub struct Quarter(pub Style);
pub struct QuarterV(pub Style);
pub struct Chamfer(pub Style);
pub struct Corners(pub Style);

border! {
    Square {
        "┌" "─" "┐"
        "│"     "│"
        "└" "─" "┘"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    SquareBold {
        "┏" "━" "┓"
        "┃"     "┃"
        "┗" "━" "┛"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Tab {
        "╭" "─" "╮"
        "│"     "│"
        "│" " " "│"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Lozenge {
        "╭" "─" "╮"
        "│"     "│"
        "╰" "─" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Brace {
        "╭" "" "╮"
        "│"    "│"
        "╰" "" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    LozengeDotted {
        "╭" "┅" "╮"
        "┇"     "┇"
        "╰" "┅" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Quarter {
        "▎" "▔" "🮇"
        "▎"     "🮇"
        "▎" "▁" "🮇"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    QuarterV {
        "▎" "" "🮇"
        "▎"    "🮇"
        "▎" "" "🮇"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Chamfer {
        "🭂" "▔" "🭍"
        "▎"     "🮇"
        "🭓" "▁" "🭞"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    Corners {
        "🬆" "" "🬊" // 🬴 🬸
        ""     ""
        "🬱" "" "🬵"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    }
}

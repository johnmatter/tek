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
    area:    Rect,
}
impl Engine for Tui {
    type HandleInput = Self;
    type Handled  = bool;
    type RenderInput = Self;
    type Rendered = Rect;
    fn exited (&self) -> bool {
        self.exited.fetch_and(true, Ordering::Relaxed)
    }
    fn setup (&mut self) -> Usually<()> {
        let better_panic_handler = Settings::auto().verbosity(Verbosity::Full).create_panic_handler();
        std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo|{
            stdout().execute(LeaveAlternateScreen).unwrap();
            disable_raw_mode().unwrap();
            better_panic_handler(info);
        }));
        stdout().execute(EnterAlternateScreen)?;
        enable_raw_mode().map_err(Into::into)
    }
    fn teardown (&mut self) -> Usually<()> {
        stdout().execute(LeaveAlternateScreen)?;
        disable_raw_mode().map_err(Into::into)
    }
    fn handle (&self, _: &mut impl Handle<Self>) -> Usually<()> {
        Ok(())
    }
    fn render (&mut self, _: &impl Render<Self>) -> Usually<()> {
        Ok(())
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
            area,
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
                if let (Ok(mut engine), Ok(state)) = (engine.write(), state.try_read()) {
                    if engine.exited() {
                        break
                    }
                    engine.render(&*state).expect("render failed");
                    engine.flip();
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
    pub fn area (&self) -> Rect {
        self.area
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
    pub fn buffer_update (&mut self, area: Rect, callback: &impl Fn(&mut Cell, u16, u16)) {
        buffer_update(self.buffer(), area, callback)
    }
    pub fn fill_bg (&mut self, area: Rect, color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_bg(color);})
    }
    pub fn fill_fg (&mut self, area: Rect, color: Color) {
        self.buffer_update(area, &|cell,_,_|{cell.set_fg(color);})
    }
    pub fn fill_ul (&mut self, area: Rect, color: Color) {
        self.buffer_update(area, &|cell,_,_|{
            cell.modifier = ratatui::prelude::Modifier::UNDERLINED;
            cell.underline_color = color;
        })
    }
    pub fn fill_char (&mut self, area: Rect, c: char) {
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
    ) -> Perhaps<Rect> {
        let text = text.as_ref();
        let buf = self.buffer();
        if x < buf.area.width && y < buf.area.height {
            buf.set_string(x, y, text, style.unwrap_or(Style::default()));
        }
        Ok(Some(Rect { x, y, width: text.len() as u16, height: 1 }))
    }
    #[inline]
    pub fn alter_area (
        &mut self, alter: impl Fn(u16, u16, u16, u16)->(u16, u16, u16, u16)
    ) -> &mut Self {
        let (x, y, width, height) = alter(
            self.area.x, self.area.y, self.area.width, self.area.height
        );
        self.with_area(x, y, width, height)
    }
    #[inline]
    pub fn with_area (&mut self, x: u16, y: u16, w: u16, h: u16) -> &mut Self {
        self.with_rect(Rect { x, y, width: w, height: h });
        self
    }
    #[inline]
    pub fn with_rect (&mut self, area: Rect) -> &mut Self {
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

/// Rendering unit struct to Ratatui returns zero-sized [Rect] at render coordinates.
impl Render<Tui> for () {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        Ok(Some(Rect { x: to.area.x, y: to.area.y, width: 0, height: 0 }))
    }
}

pub fn center_box (area: Rect, w: u16, h: u16) -> Rect {
    let width  = w.min(area.width * 3 / 5);
    let height = h.min(area.width * 3 / 5);
    let x = area.x + (area.width  - width)  / 2;
    let y = area.y + (area.height - height) / 2;
    Rect { x, y, width, height }
}

pub fn half_block (lower: bool, upper: bool) -> Option<char> {
    match (lower, upper) {
        (true, true)  => Some('█'),
        (true, false) => Some('▄'),
        (false, true) => Some('▀'),
        _ => None
    }
}

pub struct FillBg(pub Color);

impl Render<Tui> for FillBg {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        to.fill_bg(to.area, self.0);
        Ok(Some(to.area))
    }
}

pub trait BorderStyle {
    const NW: &'static str = "";
    const N:  &'static str = "";
    const NE: &'static str = "";
    const E:  &'static str = "";
    const SE: &'static str = "";
    const S:  &'static str = "";
    const SW: &'static str = "";
    const W:  &'static str = "";

    #[inline]
    fn draw <'a> (&self, to: &mut Tui) -> Perhaps<Rect> {
        self.draw_horizontal(to, None)?;
        self.draw_vertical(to, None)?;
        self.draw_corners(to, None)?;
        Ok(Some(to.area))
    }

    #[inline]
    fn draw_horizontal (&self, to: &mut Tui, style: Option<Style>) -> Usually<Rect> {
        let area = to.area();
        let buf = to.buffer();
        let style = style.or_else(||self.style_horizontal());
        for x in area.x..(area.x+area.width).saturating_sub(1) {
            self.draw_north(to, x, area.y, style)?;
            self.draw_south(to, x, (area.y + area.height).saturating_sub(1), style)?;
        }
        Ok(area)
    }
    #[inline]
    fn draw_north (&self, to: &mut Tui, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect> {
        to.blit(&Self::N, x, y, style)
    }
    #[inline]
    fn draw_south (&self, to: &mut Tui, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect> {
        to.blit(&Self::S, x, y, style)
    }

    #[inline]
    fn draw_vertical (&self, to: &mut Tui, style: Option<Style>) -> Usually<Rect> {
        let area = to.area();
        let style = style.or_else(||self.style_vertical());
        let Rect { x, y, width, height } = area;
        for y in y..(y+height).saturating_sub(1) {
            to.blit(&Self::W, x, y, style)?;
            to.blit(&Self::E, x + width - 1, y, style)?;
        }
        Ok(area)
    }

    #[inline]
    fn draw_corners (&self, to: &mut Tui, style: Option<Style>) -> Usually<Rect> {
        let area = to.area();
        let style = style.or_else(||self.style_corners());
        let Rect { x, y, width, height } = area;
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
    }),+) => {
        $(impl BorderStyle for $T {
            const NW: &'static str = $nw;
            const N:  &'static str = $n;
            const NE: &'static str = $ne;
            const W:  &'static str = $w;
            const E:  &'static str = $e;
            const SW: &'static str = $sw;
            const S:  &'static str = $s;
            const SE: &'static str = $se;
            $($x)*
        })+
    }
}

pub struct Lozenge(pub Style);
pub struct LozengeV(pub Style);
pub struct LozengeDotted(pub Style);
pub struct Quarter(pub Style);
pub struct QuarterV(pub Style);
pub struct Chamfer(pub Style);
pub struct Corners(pub Style);

border! {
    Lozenge {
        "╭" "─" "╮"
        "│"     "│"
        "╰" "─" "╯"
        fn style (&self) -> Option<Style> {
            Some(self.0)
        }
    },
    LozengeV {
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

impl<'a> Render<Tui> for Layered<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        let area = to.area();
        for layer in self.0.0.iter() {
            layer.render(to)?;
        }
        Ok(Some(area))
    }
}

impl<'a> Render<Tui> for Split<'a, Tui> {
    fn render (&self, to: &mut Tui) -> Perhaps<Rect> {
        Ok(Some(self.render_areas(to)?.0))
    }
}

impl<'a> Split<'a, Tui> {
    pub fn render_areas (&self, to: &mut Tui) -> Usually<(Rect, Vec<Rect>)> {
        Ok((Rect::default(), vec![]))
        //let Rect { mut x, mut y, mut width, mut height } = to.area;
        //let TuiOutput { buffer, area } = to;
        //let mut areas = vec![];
        //for (index, item) in self.items.0.iter().enumerate() {
            //if width == 0 || height == 0 {
                //break
            //}
            //if let Some(result) = item.render(&mut TuiOutput {
                //buffer: to.buffer,
                //area: Rect { x, y, width, height }
            //})? {
                //match self.direction {
                    //Direction::Down => {
                        //y += result.height;
                        //height = height.saturating_sub(result.height);
                    //},
                    //Direction::Right => {
                        //x += result.width;
                        //width = width.saturating_sub(result.width);
                    //},
                    //_ => unimplemented!()
                //};
                //areas.push(result);
                //if self.focus == Some(index) {
                    //Corners(Style::default().green().not_dim()).draw(to.buffer, result)?;
                //}
            //}
        //}
        //Ok((to.area, areas))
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

impl<R: Render<Tui>> Render<Tui> for (Offset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x + self.0.0,
            y + self.0.1,
            width.saturating_sub(self.0.0),
            height.saturating_sub(self.0.1),
        )))
    }
}

impl<R: Render<Tui>> Render<Tui> for (Inset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x + self.0.0,
            y + self.0.1,
            width.saturating_sub(self.0.0 + self.0.2),
            height.saturating_sub(self.0.1 + self.0.3),
        )))
    }
}

impl<R: Render<Tui>> Render<Tui> for (Outset<u16>, R) {
    fn render (&self, engine: &mut Tui) -> Perhaps<Rect> {
        self.1.render(engine.alter_area(|x, y, width, height|(
            x.saturating_sub(self.0.0),
            y.saturating_sub(self.0.1),
            width  + self.0.0 + self.0.2,
            height + self.0.1 + self.0.3,
        )))
    }
}

pub fn buffer_update (buf: &mut Buffer, area: Rect, callback: &impl Fn(&mut Cell, u16, u16)) {
    for row in 0..area.height {
        let y = area.y + row;
        for col in 0..area.width {
            let x = area.x + col;
            if x < buf.area.width && y < buf.area.height {
                callback(buf.get_mut(x, y), col, row);
            }
        }
    }
}

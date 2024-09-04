use crate::*;

pub(crate) use ratatui::buffer::Cell;
use ratatui::backend::Backend;

pub struct TuiOutput<'a> {
    pub buffer: &'a mut Buffer,
    pub area:   Rect
}
impl<'a> TuiOutput<'a> {
    pub fn area (&'a mut self, area: Rect) -> Self {
        Self { buffer: self.buffer, area }
    }
}

/// Main thread render loop
pub fn tui_render_thread <T> (exited: &Arc<AtomicBool>, device: &Arc<RwLock<T>>)
    -> Usually<JoinHandle<()>>
where
    T: for <'a> Render<'a, TuiOutput<'a>, Rect> + 'static
{
    let exited      = exited.clone();
    let device      = device.clone();
    let mut backend = CrosstermBackend::new(stdout());
    let area        = backend.size()?;
    let mut buffers = [Buffer::empty(area), Buffer::empty(area)];
    let mut index   = 0;
    let sleep       = Duration::from_millis(20);
    Ok(spawn(move || {
        loop {
            if let Ok(device) = device.try_read() {
                let mut target = TuiOutput { buffer: &mut buffers[index], area };
                device.render(&mut target).expect("render failed");
                let previous_buffer = &buffers[1 - index];
                let current_buffer  = &buffers[index];
                let updates = previous_buffer.diff(current_buffer);
                backend.draw(updates.into_iter()).expect("failed to render");
                buffers[1 - index].reset();
                index = 1 - index;
            }
            if exited.fetch_and(true, Ordering::Relaxed) {
                break
            }
            std::thread::sleep(sleep);
        }
    }))
}

/// Set up panic hook
pub fn panic_hook_setup () {
    let better_panic_handler = Settings::auto().verbosity(Verbosity::Full).create_panic_handler();
    std::panic::set_hook(Box::new(move |info: &std::panic::PanicInfo|{
        stdout().execute(LeaveAlternateScreen).unwrap();
        disable_raw_mode().unwrap();
        better_panic_handler(info);
    }));
}

/// Set up terminal
pub fn terminal_setup () -> Usually<()> {
    stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    Ok(())
}

/// Cleanup
pub fn terminal_teardown () -> Usually<()> {
    stdout().execute(LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}

/// A simpler analog to [Render].
pub trait Blit {
    // Render something to X, Y coordinates in a buffer, ignoring width/height.
    fn blit (&self, buf: &mut Buffer, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect>;
}

/// Text can be rendered.
impl<T: AsRef<str>> Blit for T {
    fn blit (&self, buf: &mut Buffer, x: u16, y: u16, style: Option<Style>) -> Perhaps<Rect> {
        if x < buf.area.width && y < buf.area.height {
            buf.set_string(x, y, self.as_ref(), style.unwrap_or(Style::default()));
        }
        Ok(Some(Rect { x, y, width: self.as_ref().len() as u16, height: 1 }))
    }
}

/// Rendering unit struct to Ratatui returns zero-sized [Rect] at render coordinates.
impl<'a> Render<'a, TuiOutput<'a>, Rect> for () {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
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

impl<'a> Render<'a, TuiOutput<'a>, Rect> for FillBg {
    fn render (&self, to: &mut TuiOutput<'a>) -> Perhaps<Rect> {
        fill_bg(to.buffer, to.area, self.0);
        Ok(Some(to.area))
    }
}

pub fn make_dim (buf: &mut Buffer) {
    for cell in buf.content.iter_mut() {
        cell.bg = ratatui::style::Color::Rgb(30,30,30);
        cell.fg = ratatui::style::Color::Rgb(100,100,100);
        cell.modifier = ratatui::style::Modifier::DIM;
    }
}

pub fn buffer_update (
    buf: &mut Buffer, area: Rect, callback: &impl Fn(&mut Cell, u16, u16)
) {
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

pub fn fill_fg (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_fg(color);})
}

pub fn fill_bg (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_bg(color);})
}

pub fn fill_ul (buf: &mut Buffer, area: Rect, color: Color) {
    buffer_update(buf, area, &|cell,_,_|{
        cell.modifier = ratatui::prelude::Modifier::UNDERLINED;
        cell.underline_color = color;
    })
}

pub fn fill_char (buf: &mut Buffer, area: Rect, c: char) {
    buffer_update(buf, area, &|cell,_,_|{cell.set_char(c);})
}

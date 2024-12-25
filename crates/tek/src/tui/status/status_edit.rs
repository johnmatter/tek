use crate::*;
use super::*;

pub struct PhraseEditStatus<'a>(pub &'a PhraseEditorModel);
render!(<Tui>|self:PhraseEditStatus<'a>|{
    let (color, name, length, looped) = if let Some(phrase) = self.0.phrase().as_ref().map(|p|p.read().unwrap()) {
        (phrase.color, phrase.name.clone(), phrase.length, phrase.looped)
    } else {
        (ItemPalette::from(TuiTheme::g(64)), String::new(), 0, false)
    };
    let bg = color.darkest.rgb;
    let fg = color.lightest.rgb;
    let field = move|x, y|row!([
        Tui::fg_bg(color.lighter.rgb, color.darker.rgb, Tui::bold(true, x)),
        Tui::fg_bg(color.light.rgb, color.darker.rgb, Tui::bold(true, "│")),
        Fill::w(Tui::fg_bg(color.lightest.rgb, color.dark.rgb, &y)),
    ]);
    Fill::w(Tui::fg_bg(fg, bg, row!([
        Fixed::wh(26, 3, col!(![
            field("   Edit", format!("{name}")),
            field(" Length", format!("{length}")),
            field("   Loop", format!("{looped}"))])),
        Fixed::wh(30, 3, col!(![
            field(" Time", format!("{}/{}-{} ({}*{}) {}",
                self.0.time_point(), self.0.time_start().get(), self.0.time_end(),
                self.0.time_axis().get(), self.0.time_zoom().get(),
                if self.0.time_lock().get() { "[lock]" } else { "      " })),
            field(" Note", format!("{} ({}) {} | {}-{} ({})",
                self.0.note_point(), to_note_name(self.0.note_point()), self.0.note_len(),
                to_note_name(self.0.note_lo().get()), to_note_name(self.0.note_hi()),
                self.0.note_axis().get()))]))])))});

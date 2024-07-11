use crate::core::*;
use crate::model::*;

pub fn render (state: &Sampler, buf: &mut Buffer, Rect { x, y, height, .. }: Rect)
    -> Usually<Rect>
{
    let style = Style::default().gray();
    let title = format!(" {} ({})", state.name, state.voices.len());
    title.blit(buf, x+1, y, Some(style.white().bold().not_dim()))?;
    let mut width = title.len() + 2;
    for (i, (note, sample)) in state.samples.iter().enumerate() {
        let style = if i == state.cursor.0 {
            Style::default().green()
        } else {
            Style::default()
        };
        let i = i as u16;
        let y1 = y+1+i;
        if y1 >= y + height {
            break
        }
        if i as usize == state.cursor.0 {
            "⯈".blit(buf, x+1, y1, Some(style.bold()))?;
        }
        let label1 = format!("{note:3} {:8}", sample.name);
        let label2 = format!("{:>6} {:>6}", sample.start, sample.end);
        label1.blit(buf, x+2, y1, Some(style.bold()))?;
        label2.blit(buf, x+3+label1.len()as u16, y1, Some(style))?;
        width = width.max(label1.len() + label2.len() + 4);
    }
    let height = ((2 + state.samples.len()) as u16).min(height);
    Ok(Rect { x, y, width: width as u16, height })
}

//fn render_table (
    //state:  &mut Sampler,
    //stdout: &mut Stdout,
    //offset: (u16, u16),
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    //stdout.queue(move_to(0, 3))?.queue(
        //Print(" Name     Rate     Trigger      Route")
    //)?;
    //for (i, sample) in state.samples.lock().unwrap().iter().enumerate() {
        //let row = 4 + i as u16;
        //for (j, (column, field)) in [
            //(0,  format!(" {:7} ",    sample.name)),
            //(9,  format!(" {:.1}Hz ", sample.rate)),
            //(18, format!(" MIDI C{} {} ", sample.trigger.0, sample.trigger.1)),
            //(33, format!(" {:.1}dB -> Output ", sample.gain)),
            //(50, format!(" {} ", sample.playing.unwrap_or(0))),
        //].into_iter().enumerate() {
            //stdout.queue(move_to(column, row))?;
            //if state.selected_sample == i && state.selected_column == j {
                //stdout.queue(PrintStyledContent(field.to_string().bold().reverse()))?;
            //} else {
                //stdout.queue(PrintStyledContent(field.to_string().bold()))?;
            //}
        //}
    //}
    //Ok(())
//}

//fn render_meters (
    //state:  &mut Sampler,
    //stdout: &mut Stdout,
    //offset: (u16, u16),
//) -> Result<(), Box<dyn Error>> {
    //let move_to = |col, row| crossterm::cursor::MoveTo(offset.0 + col, offset.1 + row);
    //for (i, sample) in state.samples.lock().iter().enumerate() {
        //let row = 4 + i as u16;
        //stdout.queue(move_to(32, row))?.queue(
            //PrintStyledContent("▁".green())
        //)?;
    //}
    //Ok(())
//}


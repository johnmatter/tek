use crate::prelude::*;

pub struct Chain {
    name:    String,
    focused: bool,
    focus:   usize,
    items:   Vec<Box<dyn Device>>,
    view:    ChainView
}

pub enum ChainView {
    Hidden,
    Compact,
    Row,
    Column,
}

impl Chain {
    pub fn new (name: &str, items: Vec<Box<dyn Device>>) -> Result<DynamicDevice<Self>, Box<dyn Error>> {
        Ok(DynamicDevice::new(render, handle, process, Self {
            name: name.into(),
            focused: false,
            focus: 0,
            items,
            view: ChainView::Column
        }))
    }
}

pub fn process (_: &mut Chain, _: &Client, _: &ProcessScope) -> Control {
    Control::Continue
}

pub fn render (state: &Chain, buf: &mut Buffer, area: Rect)
    -> Usually<Rect>
{
    let Rect { x, y, .. } = area;
    Ok(match state.view {
        ChainView::Hidden => Rect { x, y, width: 0, height: 0 },
        ChainView::Compact => {
            let area = Rect { x, y, width: (state.name.len() + 4) as u16, height: 3 };
            buf.set_string(area.x + 2, area.y + 1, &state.name, Style::default());
            draw_box_styled(buf, area, Some(Style::default().dim()))
        },
        ChainView::Row => {
            let (area, areas) = draw_row(&state.items, buf, area, 0)?;
            draw_box_styled(buf, area, Some(Style::default().dim()))
        },
        ChainView::Column => {
            let (area, areas) = draw_column(&state.items, buf, area, 0)?;
            //draw_box_styled(buf, area, Some(if state.focused {
                //Style::default().dim()
            //} else {
                //Style::default().not_dim()
            //}));
            draw_box_styled(buf, areas[state.focus], Some(if state.focused {
                Style::default().green().not_dim()
            } else {
                Style::default().green().dim()
            }));
            area
        },
    })
    //let area = Rect { x, y, width: 40, height: 30 };
    //let mut y = area.y;
    //buf.set_string(area.x, y, "│", Style::default().black());
    //buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
    //buf.set_string(area.x + 2, y, "Input...", Style::default().dim());
    //let mut x = 0u16;
    //for (i, device) in state.items.iter().enumerate() {
        //let result = device.render(buf, Rect {
            //x: area.x,
            //y,
            //width: area.width,
            //height: 21//area.height.saturating_sub(y)
        //})?;
        //if i == state.focus {
            //if state.focused {
                //draw_box_styled(buf, result, Some(Style::default().green().not_dim()))
            //} else {
                //draw_box_styled_dotted(buf, result, Some(Style::default().green().dim()))
            //};
        //};
        ////let result = Rect { x: 0, y: 0, width: result.width, height: 21 };
        //x = x.max(result.width);
        //y = y + result.height;
        ////y = y + 1;
        //buf.set_string(area.x, y, "│", Style::default().black());
        //buf.set_string(area.x + area.width - 1, y, "│", Style::default().black());
        //buf.set_string(area.x + 2, y, "      Patch in ┐ │ └ Patch out", Style::default().dim());
        //y = y + 1;
        ////buf.set_string(area.x, y, format!("{y}---BOT---"), Style::default().red());
        ////buf.set_string(area.x + area.width - 1, area.y + 1, "│", Style::default().black());
        ////buf.set_string(area.x + 2, y, "Patch...", Style::default().dim());
    //}
    //Ok(draw_box(buf, Rect {
        //x: area.x,
        //y: area.y,
        //width:  area.width,
        //height: y - area.y,
    //}))
}

impl Focus for Chain {
    fn unfocus (&mut self) {
        self.focused = false
    }
    fn focused (&self) -> Option<&Box<dyn Device>> {
        match self.focused {
            true  => self.items.get(self.focus),
            false => None
        }
    }
    fn focused_mut (&mut self) -> Option<&mut Box<dyn Device>> {
        match self.focused {
            true  => self.items.get_mut(self.focus),
            false => None
        }
    }
    fn handle_focus (&mut self, event: &FocusEvent) -> Usually<bool> {
        Ok(match event {
            FocusEvent::Backward => {
                if self.focus == 0 {
                    self.focus = self.items.len();
                }
                self.focus = self.focus - 1;
                true
            },
            FocusEvent::Forward => {
                self.focus = self.focus + 1;
                if self.focus >= self.items.len() {
                    self.focus = 0;
                }
                true
            },
            FocusEvent::Inward => {
                self.focused = true;
                self.items[self.focus].handle(&AppEvent::Focus)?;
                true
            },
            FocusEvent::Outward => {
                if self.focused {
                    self.focused = false;
                    self.items[self.focus].handle(&AppEvent::Blur)?;
                    true
                } else {
                    false
                }
            },
        })
    }
}

pub fn handle (state: &mut Chain, event: &AppEvent) -> Usually<bool> {
    handle_focus(state, event, keymap!(Chain {
        [Up,    NONE, "focus_up",   "focus row above",
            |s: &mut Chain|s.handle_focus(&FocusEvent::Backward)],
        [Down,  NONE, "focus_down", "focus row below",
            |s: &mut Chain|s.handle_focus(&FocusEvent::Forward)],
        [Enter, NONE, "focus_down", "focus row below",
            |s: &mut Chain|s.handle_focus(&FocusEvent::Inward)],
        [Esc,   NONE, "focus_down", "focus row below",
            |s: &mut Chain|s.handle_focus(&FocusEvent::Outward)]
    }))
}

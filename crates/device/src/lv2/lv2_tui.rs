use crate::*;
use super::*;

impl Content<TuiOut> for Lv2 {
    fn render (&self, to: &mut TuiOut) {
        let area = to.area();
        let [x, y, _, height] = area;
        let mut width = 20u16;
        //match &self.plugin {
            //Some(PluginKind::LV2(LV2Plugin { port_list, instance, .. })) => {
        let start = self.selected.saturating_sub((height as usize / 2).saturating_sub(1));
        let end   = start + height as usize - 2;
        //draw_box(buf, Rect { x, y, width, height });
        for i in start..end {
            if let Some(port) = self.lv2_port_list.get(i) {
                let value = if let Some(value) = self.lv2_instance.control_input(port.index) {
                    value
                } else {
                    port.default_value
                };
                //let label = &format!("C·· M·· {:25} = {value:.03}", port.name);
                let label = &format!("{:25} = {value:.03}", port.name);
                width = width.max(label.len() as u16 + 4);
                let style = if i == self.selected {
                    Some(Style::default().green())
                } else {
                    None
                } ;
                to.blit(&label, x + 2, y + 1 + i as u16 - start as u16, style);
            } else {
                break
            }
        }
            //}
            //_ => {}
        //};
        draw_header(self, to, x, y, width);
    }
}

fn draw_header (state: &Lv2, to: &mut TuiOut, x: u16, y: u16, w: u16) {
    let style  = Style::default().gray();
    let label1 = format!(" {}", state.name);
    to.blit(&label1, x + 1, y, Some(style.white().bold()));
    if let Some(ref path) = state.path {
        let label2 = format!("{}…", &path[..((w as usize - 10).min(path.len()))]);
        to.blit(&label2, x + 2 + label1.len() as u16, y, Some(style.not_dim()));
    }
    //Ok(Rect { x, y, width: w, height: 1 })
}

//handle!(TuiIn: |self:Plugin, from|{
    //match from.event() {
        //kpat!(KeyCode::Up) => {
            //self.selected = self.selected.saturating_sub(1);
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::Down) => {
            //self.selected = (self.selected + 1).min(match &self.plugin {
                //Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
                //_ => unimplemented!()
            //});
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::PageUp) => {
            //self.selected = self.selected.saturating_sub(8);
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::PageDown) => {
            //self.selected = (self.selected + 10).min(match &self.plugin {
                //Some(PluginKind::LV2(LV2Plugin { port_list, .. })) => port_list.len() - 1,
                //_ => unimplemented!()
            //});
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::Char(',')) => {
            //match self.plugin.as_mut() {
                //Some(PluginKind::LV2(LV2Plugin { port_list, ref mut instance, .. })) => {
                    //let index = port_list[self.selected].index;
                    //if let Some(value) = instance.control_input(index) {
                        //instance.set_control_input(index, value - 0.01);
                    //}
                //},
                //_ => {}
            //}
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::Char('.')) => {
            //match self.plugin.as_mut() {
                //Some(PluginKind::LV2(LV2Plugin { port_list, ref mut instance, .. })) => {
                    //let index = port_list[self.selected].index;
                    //if let Some(value) = instance.control_input(index) {
                        //instance.set_control_input(index, value + 0.01);
                    //}
                //},
                //_ => {}
            //}
            //Ok(Some(true))
        //},
        //kpat!(KeyCode::Char('g')) => {
            //match self.plugin {
                ////Some(PluginKind::LV2(ref mut plugin)) => {
                    ////plugin.ui_thread = Some(run_lv2_ui(LV2PluginUI::new()?)?);
                ////},
                //Some(_) => unreachable!(),
                //None => {}
            //}
            //Ok(Some(true))
        //},
        //_ => Ok(None)
    //}
//});

//from_atom!("plugin/lv2" => |jack: &Jack, args| -> Plugin {
    //let mut name = String::new();
    //let mut path = String::new();
    //atom!(atom in args {
        //Atom::Map(map) => {
            //if let Some(Atom::Str(n)) = map.get(&Atom::Key(":name")) {
                //name = String::from(*n);
            //}
            //if let Some(Atom::Str(p)) = map.get(&Atom::Key(":path")) {
                //path = String::from(*p);
            //}
        //},
        //_ => panic!("unexpected in lv2 '{name}'"),
    //});
    //Plugin::new_lv2(jack, &name, &path)
//});

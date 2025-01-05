use crate::*;
use super::*;

pub struct ArrangerVCursor {
    cols:     Vec<(usize, usize)>,
    rows:     Vec<(usize, usize)>,
    color:    ItemPalette,
    reticle:  Reticle,
    selected: ArrangerSelection,
    scenes_w: u16,
}

from!(|args:(&ArrangerTui, usize)|ArrangerVCursor = Self {
    cols:     ArrangerTrack::widths(&args.0.tracks),
    rows:     ArrangerScene::ppqs(&args.0.scenes, args.1),
    selected: args.0.selected(),
    scenes_w: SCENES_W_OFFSET + ArrangerScene::longest_name(&args.0.scenes) as u16,
    color:    args.0.color,
    reticle:  Reticle(Style {
        fg:              Some(args.0.color.lighter.rgb),
        bg:              None,
        underline_color: None,
        add_modifier:    Modifier::empty(),
        sub_modifier:    Modifier::DIM
    }),
});
impl Content<TuiOut> for ArrangerVCursor {
    fn render (&self, to: &mut TuiOut) {
        let area     = to.area();
        let focused  = true;
        let selected = self.selected;
        let get_track_area = |t: usize| [
            self.scenes_w + area.x() + self.cols[t].1 as u16, area.y(),
            self.cols[t].0 as u16, area.h(),
        ];
        let get_scene_area = |s: usize| [
            area.x(), HEADER_H + area.y() + (self.rows[s].1 / PPQ) as u16,
            area.w(), (self.rows[s].0 / PPQ) as u16
        ];
        let get_clip_area = |t: usize, s: usize| [
            (self.scenes_w + area.x() + self.cols[t].1 as u16).saturating_sub(1),
            HEADER_H + area.y() + (self.rows[s].1/PPQ) as u16,
            self.cols[t].0 as u16 + 2,
            (self.rows[s].0 / PPQ) as u16
        ];
        let mut track_area: Option<[u16;4]> = None;
        let mut scene_area: Option<[u16;4]> = None;
        let mut clip_area:  Option<[u16;4]> = None;
        let area = match selected {
            ArrangerSelection::Mix => area,
            ArrangerSelection::Track(t) => {
                track_area = Some(get_track_area(t));
                area
            },
            ArrangerSelection::Scene(s) => {
                scene_area = Some(get_scene_area(s));
                area
            },
            ArrangerSelection::Clip(t, s) => {
                track_area = Some(get_track_area(t));
                scene_area = Some(get_scene_area(s));
                clip_area  = Some(get_clip_area(t, s));
                area
            },
        };
        let bg = self.color.lighter.rgb;//Color::Rgb(0, 255, 0);
        if let Some([x, y, width, height]) = track_area {
            to.fill_fg([x,         y, 1, height], bg);
            to.fill_fg([x + width, y, 1, height], bg);
        }
        if let Some([_, y, _, height]) = scene_area {
            to.fill_ul([area.x(), y - 1,          area.w(), 1], bg);
            to.fill_ul([area.x(), y + height - 1, area.w(), 1], bg);
        }
        if focused {
            to.place(if let Some(clip_area) = clip_area {
                clip_area
            } else if let Some(track_area) = track_area {
                track_area.clip_h(HEADER_H)
            } else if let Some(scene_area) = scene_area {
                scene_area.clip_w(self.scenes_w)
            } else {
                area.clip_w(self.scenes_w).clip_h(HEADER_H)
            }, &self.reticle)
        };
    }
}

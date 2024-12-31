use crate::*;
mod v_clips;  pub(crate) use self::v_clips::*;
mod v_cursor; pub(crate) use self::v_cursor::*;
mod v_head;   pub(crate) use self::v_head::*;
mod v_io;     pub(crate) use self::v_io::*;
mod v_sep;    pub(crate) use self::v_sep::*;
// egyptian snakes den
const HEADER_H:        u16 = 5;
const SCENES_W_OFFSET: u16 = 3;
impl ArrangerTui {
    pub fn render_mode_v (state: &ArrangerTui, factor: usize) -> impl Content<Tui> + use<'_> {
        lay!(
            ArrangerVColSep::from(state),
            ArrangerVRowSep::from((state, factor)),
            col!(
                ArrangerVHead::from(state),
                ArrangerVIns::from(state),
                ArrangerVClips::new(state, factor),
                ArrangerVOuts::from(state),
            ),
            ArrangerVCursor::from((state, factor)),
        )
    }
}

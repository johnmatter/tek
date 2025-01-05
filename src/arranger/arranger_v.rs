use crate::*;
// egyptian snakes den
pub(crate) const HEADER_H:        u16 = 5;
pub(crate) const SCENES_W_OFFSET: u16 = 3;
impl ArrangerTui {
    pub fn render_mode_v (state: &ArrangerTui, factor: usize) -> impl Content<TuiOut> + use<'_> {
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

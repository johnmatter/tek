use crate::*;

/// Layout for standalone arranger app.
impl Content for Arranger<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        let focused   = self.arrangement.focused;
        let border_bg = Arranger::<Tui>::border_bg();
        let border_fg = Arranger::<Tui>::border_fg(focused);
        let title_fg  = Arranger::<Tui>::title_fg(focused);
        let border    = Lozenge(Style::default().bg(border_bg).fg(border_fg));
        let entered   = if self.arrangement.entered { "■" } else { " " };
        Split::down(
            1,
            row!(menu in self.menu.menus.iter() => {
                row!(" ", menu.title.as_str(), " ")
            }),
            Split::up(
                1,
                widget(&self.status),
                Split::up(
                    1,
                    widget(&self.transport),
                    Split::down(
                        self.arrangement_split,
                        lay!(
                            widget(&self.arrangement).grow_y(1).border(border),
                            widget(&self.arrangement.size),
                            widget(&format!("[{}] Arrangement", entered)).fg(title_fg).push_x(1),
                        ),
                        Split::right(
                            self.phrases_split,
                            self.phrases.clone(),
                            widget(&self.editor),
                        )
                    )
                )
            )
        )
    }
}

impl Content for Arrangement<Tui> {
    type Engine = Tui;
    fn content (&self) -> impl Widget<Engine = Tui> {
        Layers::new(move |add|{
            match self.mode {
                ArrangementViewMode::Horizontal       => { add(&HorizontalArranger(&self))       },
                ArrangementViewMode::Vertical(factor) => { add(&VerticalArranger(&self, factor)) },
            }?;
            add(&self.size)
        })
    }
}

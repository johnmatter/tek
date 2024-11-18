use crate::*;

fn content_with_menu_and_status <'a, A, S, C> (
    content:    &'a A,
    menu_bar:   &'a Option<MenuBar<Tui, S, C>>,
    status_bar: &'a Option<impl StatusBar>
) -> impl Widget<Engine = Tui> + 'a
where
    A: Widget<Engine = Tui>,
    S: Send + Sync + 'a,
    C: Command<S>
{
    let menus = menu_bar.as_ref().map_or_else(
        ||&[] as &[Menu<_, _, _>],
        |m|m.menus.as_slice()
    );
    Either(
        menu_bar.is_none(),
        Either(
            status_bar.is_none(),
            widget(content),
            Split::up(
                1,
                widget(status_bar.as_ref().unwrap()),
                widget(content)
            ),
        ),
        Split::down(
            1,
            row!(menu in menus.iter() => {
                row!(" ", menu.title.as_str(), " ")
            }),
            widget(content)
        )
    )
}

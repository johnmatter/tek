use crate::*;
use std::marker::PhantomData;
use EdnItem::*;
pub type EdnCallback<'a, O, State> =
    dyn Fn(&'a State)-> RenderBox<'a, O> + Send + Sync + 'a;
pub type EdnRenderCallback<'a, O, State> =
    Box<EdnCallback<'a, O, State>>;
/// Provides values to the template
pub trait EdnViewData<E: Output>:
    EdnProvide<bool> +
    EdnProvide<usize> +
    EdnProvide<E::Unit> +
    EdnProvide<Box<dyn Render<E>>>
{
    fn get_bool (&self, item: EdnItem<&str>) -> bool {
        match &item {
            Num(0) => false,
            Num(_) => true,
            Sym(":true")  | Sym(":t") => true,
            Sym(":false") | Sym(":f") => false,
            _ => EdnProvide::get_or_fail(self, &item)
        }
    }
    fn get_usize (&self, item: EdnItem<&str>) -> usize {
        match &item {
            Num(n) => *n,
            _ => EdnProvide::get_or_fail(self, &item)
        }
    }
    fn get_unit (&self, item: EdnItem<&str>) -> E::Unit {
        match &item {
            Num(n) => (*n as u16).into(),
            _ => EdnProvide::get_or_fail(self, &item)
        }
    }
    fn get_content <'a> (&'a self, item: EdnItem<&str>) -> Box<dyn Render<E> + 'a> where E: 'a {
        match item.to_ref() {
            Nil    => Box::new(()),
            Exp(e) => if let [head, tail @ ..] = e.as_slice() {
                match (head, tail) {
                    (Key("when"),  [c, a]) => When(
                        self.get_bool(c.to_ref()),
                        self.get_content(a.to_ref())).boxed(),
                    (Key("either"),[c, a, b]) => Either(
                        self.get_bool(c.to_ref()),
                        self.get_content(a.to_ref()),
                        self.get_content(b.to_ref())).boxed(),

                    (Key("align/c"),  [a]) => Align::c(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/x"),  [a]) => Align::x(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/y"),  [a]) => Align::y(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/n"),  [a]) => Align::n(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/s"),  [a]) => Align::s(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/e"),  [a]) => Align::e(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/w"),  [a]) => Align::w(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/nw"), [a]) => Align::nw(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/ne"), [a]) => Align::ne(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/sw"), [a]) => Align::sw(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("align/se"), [a]) => Align::se(
                        self.get_content(a.to_ref())).boxed(),

                    (Key("bsp/a"),   [a, b]) => Bsp::a(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),
                    (Key("bsp/b"),   [a, b]) => Bsp::b(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),
                    (Key("bsp/e"),   [a, b]) => Bsp::e(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),
                    (Key("bsp/n"),   [a, b]) => Bsp::n(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),
                    (Key("bsp/s"),   [a, b]) => Bsp::s(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),
                    (Key("bsp/w"),   [a, b]) => Bsp::w(
                        self.get_content(a.to_ref()), self.get_content(b.to_ref()),).boxed(),

                    (Key("fill/x"),  [a]) => Fill::x(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("fill/y"),  [a]) => Fill::y(
                        self.get_content(a.to_ref())).boxed(),
                    (Key("fill/xy"), [a]) => Fill::xy(
                        self.get_content(a.to_ref())).boxed(),

                    (Key("fixed/x"),  [x, a])    => Fixed::x(
                        self.get_unit(x.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("fixed/y"),  [y, a])    => Fixed::y(
                        self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("fixed/xy"), [x, y, a]) => Fixed::xy(
                        self.get_unit(x.to_ref()), self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),

                    (Key("max/x"),  [x, a]) => Max::x(
                        self.get_unit(x.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("max/y"),  [y, a]) => Max::y(
                        self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),

                    (Key("push/x"), [x, a]) => Push::x(
                        self.get_unit(x.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("push/y"), [y, a]) => Push::y(
                        self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),

                    (Key("pad/x"),  [x, a])    => Padding::x(
                        self.get_unit(x.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("pad/y"),  [y, a])    => Padding::y(
                        self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("pad/xy"), [x, y, a]) => Padding::xy(
                        self.get_unit(x.to_ref()), self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),

                    (Key("grow/x"),  [x, a])    => Margin::x(
                        self.get_unit(x.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("grow/y"),  [y, a])    => Margin::y(
                        self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),
                    (Key("grow/xy"), [x, y, a]) => Margin::xy(
                        self.get_unit(x.to_ref()), self.get_unit(y.to_ref()), self.get_content(a.to_ref())).boxed(),

                    _ => todo!("{:?} {:?}", &head, &tail)
                }
            } else {
                panic!("invalid expression: {e:?}")
            },
            _ => EdnProvide::get_or_fail(self, &item)
        }
        //panic!("no content")
    }
}
impl<E: Output, T> EdnViewData<E> for T where T:
    EdnProvide<bool> +
    EdnProvide<usize> +
    EdnProvide<E::Unit> +
    EdnProvide<Box<dyn Render<E>>>
{}

/// Renders from EDN source and context.
#[derive(Default)]
pub enum EdnView<E: Output, T: EdnViewData<E>> {
    #[default]
    Inert,
    _Unused(PhantomData<E>),
    Ok(T, EdnItem<String>),
    //render: Box<dyn Fn(&'a T)->Box<dyn Render<E> + Send + Sync + 'a> + Send + Sync + 'a>
    Err(String)
}

impl<E: Output, T: EdnViewData<E>> EdnView<E, T> {
    pub fn from_source (state: T, source: &str) -> Self {
        match EdnItem::read_one(&source) {
            Ok((layout, _)) => Self::Ok(state, layout),
            Err(error) => Self::Err(format!("{error}"))
        }
    }
    pub fn from_items (state: T, items: &[EdnItem<&str>]) -> Self {
        Self::Ok(state, EdnItem::Exp(items.iter().map(|i|(*i).clone()).collect()))
    }
}

impl<E: Output, T: EdnViewData<E> + Send + Sync> Content<E> for EdnView<E, T> {
    fn content (&self) -> impl Render<E> {
        use EdnItem::*;
        match self {
            Self::Ok(s, layout) => match layout {
                Nil    => ().boxed(),
                Sym(t) => s.get_content(Sym(t.as_str())).boxed(),
                Key(t) => panic!("todo: add error handling to content() chain. unexpected key {t}"),
                Num(n) => panic!("todo: add error handling to content() chain. unexpected num {n}"),
                Exp(e) => if let [head, tail @ ..] = e.as_slice() {
                    match_exp(s, &head.to_ref(), &tail)
                } else {
                    panic!("todo: add error handling to content() chain. invalid expression {e:?}");
                },
            },
            Self::Err(_error) => {
                Box::new(())//&format!("EdnView error: {error:?}")) // FIXME: String is not Render
            },
            _ => todo!()
        }
        
    }
}

fn match_exp <'a, E: Output + 'a, State: EdnViewData<E>> (
    s:    &'a State,
    head: &EdnItem<&str>,
    tail: &'a [EdnItem<String>]
) -> Box<dyn Render<E> + 'a> {
    match (head, tail) {

        (Key("when"),  [c, a]) => When(
            s.get_bool(c.to_ref()),
            s.get_content(a.to_ref())).boxed(),

        (Key("either"),[c, a, b]) => Either(
            s.get_bool(c.to_ref()),
            s.get_content(a.to_ref()),
            s.get_content(b.to_ref())).boxed(),

        (Key("align/c"),  [a]) => Align::c(s.get_content(a.to_ref())).boxed(),
        (Key("align/x"),  [a]) => Align::x(s.get_content(a.to_ref())).boxed(),
        (Key("align/y"),  [a]) => Align::y(s.get_content(a.to_ref())).boxed(),
        (Key("align/n"),  [a]) => Align::n(s.get_content(a.to_ref())).boxed(),
        (Key("align/s"),  [a]) => Align::s(s.get_content(a.to_ref())).boxed(),
        (Key("align/e"),  [a]) => Align::e(s.get_content(a.to_ref())).boxed(),
        (Key("align/w"),  [a]) => Align::w(s.get_content(a.to_ref())).boxed(),
        (Key("align/nw"), [a]) => Align::nw(s.get_content(a.to_ref())).boxed(),
        (Key("align/ne"), [a]) => Align::ne(s.get_content(a.to_ref())).boxed(),
        (Key("align/sw"), [a]) => Align::sw(s.get_content(a.to_ref())).boxed(),
        (Key("align/se"), [a]) => Align::se(s.get_content(a.to_ref())).boxed(),

        (Key("bsp/a"),   [a, b]) => Bsp::a(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
        (Key("bsp/b"),   [a, b]) => Bsp::b(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
        (Key("bsp/e"),   [a, b]) => Bsp::e(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
        (Key("bsp/n"),   [a, b]) => Bsp::n(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
        (Key("bsp/s"),   [a, b]) => Bsp::s(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),
        (Key("bsp/w"),   [a, b]) => Bsp::w(s.get_content(a.to_ref()), s.get_content(b.to_ref()),).boxed(),

        (Key("fill/x"),  [a]) => Fill::x(s.get_content(a.to_ref())).boxed(),
        (Key("fill/y"),  [a]) => Fill::y(s.get_content(a.to_ref())).boxed(),
        (Key("fill/xy"), [a]) => Fill::xy(s.get_content(a.to_ref())).boxed(),

        (Key("fixed/x"),  [x, a])    => Fixed::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("fixed/y"),  [y, a])    => Fixed::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("fixed/xy"), [x, y, a]) => Fixed::xy(s.get_unit(x.to_ref()), s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),

        (Key("max/x"),  [x, a]) => Max::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("max/y"),  [y, a]) => Max::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),

        (Key("push/x"), [x, a]) => Push::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("push/y"), [y, a]) => Push::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),

        (Key("pad/x"),  [x, a])    => Padding::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("pad/y"),  [y, a])    => Padding::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("pad/xy"), [x, y, a]) => Padding::xy(s.get_unit(x.to_ref()), s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),

        (Key("grow/x"),  [x, a])    => Margin::x(s.get_unit(x.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("grow/y"),  [y, a])    => Margin::y(s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),
        (Key("grow/xy"), [x, y, a]) => Margin::xy(s.get_unit(x.to_ref()), s.get_unit(y.to_ref()), s.get_content(a.to_ref())).boxed(),

        _ => todo!("{:?} {:?}", &head, &tail)
    }
}

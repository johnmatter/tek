use crate::*;

pub struct Stack<E: Engine, F: Collector<E>>(pub F, pub Direction, PhantomData<E>);

impl<E: Engine, F: Collector<E>> Stack<E, F> {
    #[inline] pub fn new (direction: Direction, build: F) -> Self {
        Self(build, direction, Default::default())
    }
    #[inline] pub fn right (build: F) -> Self {
        Self::new(East, build)
    }
    #[inline] pub fn down (build: F) -> Self {
        Self::new(South, build)
    }
    #[inline] pub fn up (build: F) -> Self {
        Self::new(North, build)
    }
}

//#[macro_export] macro_rules! col {
    //([$($expr:expr),* $(,)?]) => {
        //Stack::down(move|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //(![$($expr:expr),* $(,)?]) => {
        //Stack::down(|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //($expr:expr) => {
        //Stack::down($expr)
    //};
    //($pat:pat in $collection:expr => $item:expr) => {
        //Stack::down(move|add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    //};
//}

//#[macro_export] macro_rules! col_up {
    //([$($expr:expr),* $(,)?]) => {
        //Stack::up(move|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //(![$($expr:expr),* $(,)?]) => {
        //Stack::up(|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //($expr:expr) => {
        //Stack::up(expr)
    //};
    //($pat:pat in $collection:expr => $item:expr) => {
        //Stack::up(move |add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    //};
//}

//#[macro_export] macro_rules! row {
    //([$($expr:expr),* $(,)?]) => {
        //Stack::right(move|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //(![$($expr:expr),* $(,)?]) => {
        //Stack::right(|add|{ $(add(&$expr)?;)* Ok(()) })
    //};
    //($expr:expr) => {
        //Stack::right($expr)
    //};
    //($pat:pat in $collection:expr => $item:expr) => {
        //Stack::right(move|add|{ for $pat in $collection { add(&$item)?; } Ok(()) })
    //};
//}

//impl<E: Engine, F: Collector<E>> Content<E> for Stack<E, F> {
    //fn render (&self, to: &mut E::Output) {
        //let area = to.area();
        //let mut w = 0.into();
        //let mut h = 0.into();
        //match self.1 {
            //South => {
                //(self.0)(&mut |item| {
                    //if h < area.h() {
                        //let item = Max::y(area.h() - h, Push::y(h, item));
                        //let show = item.min_size(area.wh().into())?.map(|s|s.wh());
                        //if let Some([width, height]) = show {
                            //item.render(to)?;
                            //h = h + height;
                            //if width > w { w = width }
                        //};
                    //}
                    //Ok(())
                //})?;
            //},
            //East => {
                //(self.0)(&mut |item| {
                    //if w < area.w() {
                        //let item = Max::x(area.w() - w, Push::x(w, item));
                        //let show = item.min_size(area.wh().into())?.map(|s|s.wh());
                        //if let Some([width, height]) = show {
                            //item.render(to)?;
                            //w = width + w;
                            //if height > h { h = height }
                        //};
                    //}
                    //Ok(())
                //})?;
            //},
            //North => {
                //(self.0)(&mut |item| {
                    //if h < area.h() {
                        //let show = item.min_size([area.w(), area.h().minus(h)].into())?.map(|s|s.wh());
                        //if let Some([width, height]) = show {
                            //Shrink::y(height, Push::y(area.h() - height, item))
                                //.render(to)?;
                            //h = h + height;
                            //if width > w { w = width }
                        //};
                    //}
                    //Ok(())
                //})?;
            //},
            //_ => todo!()
        //};
        //Ok(())
    //}
//}

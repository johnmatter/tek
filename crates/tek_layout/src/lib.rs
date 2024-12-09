pub(crate) use tek_core::*;

submod! {
    align
    bsp
    debug
    fill
    fixed
    grow
    inset
    layers
    max
    measure
    min
    outset
    pull
    push
    scroll
    shrink
    split
    stack
}

#[macro_export] macro_rules! lay {
    ($($expr:expr),* $(,)?) => { Layers::new(move|add|{ $(add(&$expr)?;)* Ok(()) }) }
}

#[macro_export] macro_rules! col {
    ($($expr:expr),* $(,)?) => { Stack::down(move|add|{ $(add(&$expr)?;)* Ok(()) }) };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::down(move |add|{
            for $pat in $collection { add(&$item)?; }
            Ok(())
        })
    }
}
#[macro_export] macro_rules! col_up {
    ($($expr:expr),* $(,)?) => { Stack::down(move|add|{ $(add(&$expr)?;)* Ok(()) }) };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::up(move |add|{
            for $pat in $collection { add(&$item)?; }
            Ok(())
        })
    }
}
#[macro_export] macro_rules! row {
    ($($expr:expr),* $(,)?) => { Stack::right(move|add|{ $(add(&$expr)?;)* Ok(()) }) };
    ($pat:pat in $collection:expr => $item:expr) => {
        Stack::right(move |add|{
            for $pat in $collection { add(&$item)?; }
            Ok(())
        })
    }
}

pub(crate) use tek_core::*;

submod! {
    align
    bsp
    cond
    debug
    fill
    fixed
    inset_outset
    layers
    map_reduce
    measure
    min_max
    push_pull
    scroll
    shrink_grow
    split
    //stack
}

#[macro_export] macro_rules! lay {
    ($($expr:expr),* $(,)?) => { Layers::new(move|add|{ $(add(&$expr)?;)* Ok(()) }) }
}

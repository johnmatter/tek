use crate::*;
use ::tek_engine::edn::*;

macro_rules! edn_module {
    ($name:literal = $Host:ident<$E:ident: $Engine:path> { $(
        (defn $fn:ident
            $(<$($G:ident: $Generic:ty),+>)?
            $Struct:ident($($arg:ident : $Arg:ty),*))
    )* }) => {
        pub trait $Host<$E: Engine> {
            pub fn read_one <'e> (edn: &[Edn<'e>]) -> impl Content<$E> {
                if let Some(Edn::Symbol(name)) = edn.get(0) {
                    match name {
                        $(
                            stringify!($fn) =>
                        ),*
                    }
                } else {
                    panic!("invalid edn")
                }
            }
            $(

            )*
        }
    };
}

//edn_module! {
    //(host LayoutEdn<E>)
    //(name "layout")

    //(defn when <A: Content<E>>
        //When(cond: bool, item: A))

    //(defn either <A: Content<E>, B: Content<E>>
        //Either(cond: bool, a: A, b: B))

    //(defn map <
        //A: Content<E>,
        //B: Content<E>,
        //I: Iterator<Item = A> + Send + Sync,
        //F: Fn() -> I + Send + Sync,
        //G: Fn(A, usize)->B + Send + Sync
    //>
        //Map(get_iterator: I, callback: G))
//}

use crate::*;

#[macro_export] macro_rules! run_tek_edn {
    ($source:expr) => {
        struct EdnRunner;
        impl<E: Engine> EdnLayout<E> for EdnRunner;
    }
}

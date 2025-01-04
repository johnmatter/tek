use crate::*;

#[macro_export] macro_rules! edn_context {
    ($Struct:ident |$l:lifetime, $state:ident| {
        $($key:literal = $field:ident: $Type:ty => $expr:expr,)*
    }) => {

        #[derive(Default)]
        pub struct EdnView<$l> { $($field: Option<$Type>),* }

        impl<$l> EdnView<$l> {
            pub fn parse <'e> (edn: &[Edn<'e>]) -> impl Fn(&$Struct) + use<'e> {
                let imports = Self::imports_all(edn);
                move |state| {
                    let mut context = EdnView::default();
                    for import in imports.iter() {
                        context.import(state, import)
                    }
                }
            }
            fn imports_all <'e> (edn: &[Edn<'e>]) -> Vec<&'e str> {
                let mut imports = vec![];
                for edn in edn.iter() {
                    for import in Self::imports_one(edn) {
                        imports.push(import);
                    }
                }
                imports
            }
            fn imports_one <'e> (edn: &Edn<'e>) -> Vec<&'e str> {
                match edn {
                    Edn::Symbol(import) => vec![import],
                    Edn::List(edn) => Self::imports_all(edn.as_slice()),
                    _ => vec![],
                }
            }
            pub fn import (&mut self, $state: &$l$Struct, key: &str) {
                match key {
                    $($key => self.$field = Some($expr),)*
                    _ => {}
                }
            }
        }
    }
}

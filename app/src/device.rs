use crate::*;
pub trait Device: Send + Sync + std::fmt::Debug {
    fn boxed <'a> (self) -> Box<dyn Device + 'a> where Self: Sized + 'a { Box::new(self) }
}
impl Device for Sampler {}
impl Device for Plugin {}

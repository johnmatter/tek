use crate::*;
use std::ops::Add;

pub struct Offset<N>(pub N, pub N);

impl<N: Copy> From<N> for Offset<N> {
    fn from (n: N) -> Self {
        Self(n, n)
    }
}

pub struct Inset<N>(pub N, pub N, pub N, pub N);

impl<N: Copy> From<N> for Inset<N> {
    fn from (n: N) -> Self {
        Self(n, n, n, n)
    }
}

impl<N: Copy> From<(N, N)> for Inset<N> {
    fn from ((n1, n2): (N, N)) -> Self {
        Self(n1, n2, n1, n2)
    }
}

pub struct Outset<N>(pub N, pub N, pub N, pub N);

impl<N: Copy> From<N> for Outset<N> {
    fn from (n: N) -> Self {
        Self(n, n, n, n)
    }
}

impl<N: Copy> From<(N, N)> for Outset<N> {
    fn from ((n1, n2): (N, N)) -> Self {
        Self(n1, n2, n1, n2)
    }
}

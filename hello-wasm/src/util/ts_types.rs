/// Corresponds in typescript to L & R. For L | R, see Either.
pub struct TSIntersect<L, R> {
    pub left: L,
    pub right: R,
}

pub enum TSNullable<T> {
    TSNotNull(T),
    TSNull,
}
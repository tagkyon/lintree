#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DfsEvent<T> {
    Start(T),
    Leaf(T),
    End(T),
}

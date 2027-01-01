pub trait ZipperWalker<Space> {
    type Context<'a>
    where
        Self: 'a;
    fn next<'c>(&'c mut self, space: &Space) -> Option<Self::Context<'c>>;
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}

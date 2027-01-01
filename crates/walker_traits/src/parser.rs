use std::fmt::Debug;
use std::io::Error;

pub enum ParserControl<Error> {
    Continue,
    Break(Option<Error>),
    Yield,
}
pub trait EventParser<Token>: Iterator<Item = Token> {
    type Grapheme: Ord + Copy;
    type Error: Debug;
    fn push(&mut self, g: Self::Grapheme) -> ParserControl<Self::Error>;
    fn reduce_parser(&mut self) -> ParserControl<Self::Error>;
}

pub trait ParseImmediate<Token>: EventParser<Token> {
    fn parse_immediate<I: IntoIterator<Item = Self::Grapheme>>(
        i: I,
    ) -> Result<Vec<Token>, Self::Error>;
}

impl<Token, T: Default + EventParser<Token>> ParseImmediate<Token> for T {
    fn parse_immediate<I: IntoIterator<Item = Self::Grapheme>>(
        i: I,
    ) -> Result<Vec<Token>, Self::Error> {
        let mut p = T::default();
        let mut tokens = Vec::new();
        for g in i.into_iter() {
            let r = p.push(g);
            match r {
                ParserControl::Continue => continue,
                ParserControl::Break(Some(e)) => return Err(e),
                ParserControl::Break(None) => return Ok(tokens),
                ParserControl::Yield => {
                    for tk in p.by_ref() {
                        tokens.push(tk)
                    }
                }
            }
        }
        return match p.reduce_parser() {
            ParserControl::Continue | ParserControl::Break(None) => Ok(tokens),
            ParserControl::Break(Some(e)) => Err(e),
            ParserControl::Yield => {
                for tk in p.by_ref() {
                    tokens.push(tk)
                }
                Ok(tokens)
            }
        };
    }
}
